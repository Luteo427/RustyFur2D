# Записи 1102001–1103000

[По модулям](README.md) · [Предыдущий том](symbols-1102.md) · [Следующий том](symbols-1104.md)

<a id="sym-1102001"></a>

## FSkeletonTreeItem::ToggleInlineEditorExpansion

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 48 · function

```
void FSkeletonTreeItem::ToggleInlineEditorExpansion()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1102002"></a>

## FSkeletonTreeItem::IsInlineEditorExpanded

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 49 · function

```
bool FSkeletonTreeItem::IsInlineEditorExpanded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1102003"></a>

## FSkeletonTreeItem::GetAttachName

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 50 · function

```
FName FSkeletonTreeItem::GetAttachName() const
```

Возвращает результат GetRowItemName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает GetRowItemName()
```

<a id="sym-1102004"></a>

## FSkeletonTreeItem::CanRenameItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 51 · function

```
bool FSkeletonTreeItem::CanRenameItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1102005"></a>

## FSkeletonTreeItem::RequestRename

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 52 · function

```
void FSkeletonTreeItem::RequestRename()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1102006"></a>

## FSkeletonTreeItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 53 · function

```
void FSkeletonTreeItem::OnItemDoubleClicked()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1102007"></a>

## FSkeletonTreeItem::HandleDragEnter

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 54 · function

```
void FSkeletonTreeItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1102008"></a>

## FSkeletonTreeItem::HandleDragLeave

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 55 · function

```
void FSkeletonTreeItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1102009"></a>

## FSkeletonTreeItem::HandleDrop

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 56 · function

```
FReply FSkeletonTreeItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает FReply::Unhandled()
```

<a id="sym-1102010"></a>

## FSkeletonTreeItem::GetParent

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 57 · function

```
TSharedPtr<ISkeletonTreeItem> FSkeletonTreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Parent.Pin()
```

<a id="sym-1102011"></a>

## FSkeletonTreeItem::SetParent

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 58 · function

```
void FSkeletonTreeItem::SetParent(TSharedPtr<ISkeletonTreeItem> InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в Parent значение InParent
```

<a id="sym-1102012"></a>

## FSkeletonTreeItem::GetChildren

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 59 · function

```
TArray<TSharedPtr<ISkeletonTreeItem>> & FSkeletonTreeItem::GetChildren()
```

Границы Ctags · строки 59–59

```
59 Возвращает Children
```

<a id="sym-1102013"></a>

## FSkeletonTreeItem::GetFilteredChildren

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 60 · function

```
TArray<TSharedPtr<ISkeletonTreeItem>> & FSkeletonTreeItem::GetFilteredChildren()
```

Границы Ctags · строки 60–60

```
60 Возвращает FilteredChildren
```

<a id="sym-1102014"></a>

## FSkeletonTreeItem::GetSkeletonTree

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 61 · function

```
TSharedRef<class ISkeletonTree> FSkeletonTreeItem::GetSkeletonTree() const
```

AST · строки 61–61

```
61 Возвращает SkeletonTreePtr.Pin().ToSharedRef()
```

<a id="sym-1102015"></a>

## FSkeletonTreeItem::GetEditableSkeleton

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 62 · function

```
TSharedRef<class IEditableSkeleton> FSkeletonTreeItem::GetEditableSkeleton() const
```

AST · строки 62–62

```
62 Возвращает GetSkeletonTree()->GetEditableSkeleton()
```

<a id="sym-1102016"></a>

## FSkeletonTreeItem::GetFilterResult

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 63 · function

```
ESkeletonTreeFilterResult FSkeletonTreeItem::GetFilterResult() const
```

AST · строки 63–63

```
63 Возвращает FilterResult
```

<a id="sym-1102017"></a>

## FSkeletonTreeItem::SetFilterResult

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 64 · function

```
void FSkeletonTreeItem::SetFilterResult(ESkeletonTreeFilterResult InResult)
```

Выполняет присваивание FilterResult из InResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в FilterResult значение InResult
```

<a id="sym-1102018"></a>

## FSkeletonTreeItem::OnDragDetected

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 65 · function

```
FReply FSkeletonTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает FReply::Unhandled()
```

<a id="sym-1102019"></a>

## FSkeletonTreeItem::GetObject

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 66 · function

```
UObject * FSkeletonTreeItem::GetObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-1102020"></a>

## FSkeletonTreeItem::IsInitiallyExpanded

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 67 · function

```
bool FSkeletonTreeItem::IsInitiallyExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1102021"></a>

## FSkeletonTreeSelection::FSkeletonTreeSelection

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 16 · function

```
FSkeletonTreeSelection::FSkeletonTreeSelection(TArray<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems)
```

AST · строки 16–19

```
17 Инициализирует — : SelectedItems(InSelectedItems)
18 Пустое тело функции.
```

<a id="sym-1102022"></a>

## FSkeletonTreeSelection::FSkeletonTreeSelection

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 21 · function

```
FSkeletonTreeSelection::FSkeletonTreeSelection(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems)
```

AST · строки 21–24

```
22 Инициализирует — : SelectedItems(InSelectedItems)
23 Пустое тело функции.
```

<a id="sym-1102023"></a>

## FSkeletonTreeSelection::IsMultipleItemsSelected

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 26 · function

```
bool FSkeletonTreeSelection::IsMultipleItemsSelected() const
```

AST · строки 26–29

```
28 Возвращает SelectedItems.Num() > 1
```

<a id="sym-1102024"></a>

## FSkeletonTreeSelection::IsSingleItemSelected

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 31 · function

```
bool FSkeletonTreeSelection::IsSingleItemSelected() const
```

AST · строки 31–34

```
33 Возвращает SelectedItems.Num() == 1
```

<a id="sym-1102025"></a>

## FSkeletonTreeSelection::IsSingleOfTypeSelected

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 37 · function

```
bool FSkeletonTreeSelection::IsSingleOfTypeSelected() const
```

AST · строки 37–44

```
39 Если (IsSingleItemSelected())
41   Возвращает SelectedItems[0]->IsOfType<ItemType>()
43 Возвращает false
```

<a id="sym-1102026"></a>

## FSkeletonTreeSelection::IsSingleOfTypesSelected

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 47 · function

```
bool FSkeletonTreeSelection::IsSingleOfTypesSelected() const
```

AST · строки 47–55

```
49 Если (IsSingleItemSelected())
51   Объявляет — const bool bTypeResults[] = { false, (SelectedItems[0]->IsOfType<ItemTypes>())... };
52   Возвращает Algo::AnyOf(bTypeResults)
54 Возвращает false
```

<a id="sym-1102027"></a>

## FSkeletonTreeSelection::GetSingleSelectedItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 57 · function

```
TSharedPtr<ISkeletonTreeItem> FSkeletonTreeSelection::GetSingleSelectedItem()
```

AST · строки 57–61

```
59 Вызывает check(IsSingleItemSelected())
60 Возвращает SelectedItems[0]
```

<a id="sym-1102028"></a>

## FSkeletonTreeSelection::HasSelectedOfType

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 64 · function

```
bool FSkeletonTreeSelection::HasSelectedOfType() const
```

AST · строки 64–75

```
66 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
68   Если (SelectedItem->IsOfType<ItemType>())
70     Возвращает true
74 Возвращает false
```

<a id="sym-1102029"></a>

## FSkeletonTreeSelection::HasSelectedOfTypes

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 78 · function

```
bool FSkeletonTreeSelection::HasSelectedOfTypes() const
```

AST · строки 78–90

```
80 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
82   Объявляет — const bool bTypeResults[] = { false, (SelectedItem->IsOfType<ItemTypes>())... };
83   Если (Algo::AnyOf(bTypeResults))
85     Возвращает true
89 Возвращает false
```

<a id="sym-1102030"></a>

## FSkeletonTreeSelection::GetSelectedItems

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 93 · function

```
TArray<TSharedPtr<ItemType>> FSkeletonTreeSelection::GetSelectedItems() const
```

AST · строки 93–104

```
95 Объявляет — TArray<TSharedPtr<ItemType>> Items;
96 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
98   Если (SelectedItem->IsOfType<ItemType>())
100     Вызывает Items.Add(StaticCastSharedPtr<ItemType>(SelectedItem))
103 Возвращает Items
```

<a id="sym-1102031"></a>

## FSkeletonTreeSelection::GetSelectedItemsOfTypes

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 107 · function

```
TArray<TSharedPtr<ISkeletonTreeItem>> FSkeletonTreeSelection::GetSelectedItemsOfTypes() const
```

AST · строки 107–119

```
109 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items;
110 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
112   Объявляет — const bool bTypeResults[] = { false, (SelectedItem->IsOfType<ItemTypes>())... };
113   Если (Algo::AnyOf(bTypeResults))
115     Вызывает Items.Add(SelectedItem)
118 Возвращает Items
```

<a id="sym-1102032"></a>

## FSkeletonTreeSelection::GetSelectedItemsByTypeId

Source/Editor/SkeletonEditor/Public/SkeletonTreeSelection.h, строка 121 · function

```
TArray<TSharedPtr<ISkeletonTreeItem>> FSkeletonTreeSelection::GetSelectedItemsByTypeId(const FName & InTypeId) const
```

AST · строки 121–132

```
123 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items;
124 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
126   Если (SelectedItem->IsOfTypeByName(InTypeId))
128     Вызывает Items.Add(SelectedItem)
131 Возвращает Items
```

<a id="sym-1102033"></a>

## FSourceControlWindowExtenderModule::StartupModule

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 30 · prototype

```
void FSourceControlWindowExtenderModule::StartupModule()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102050)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1102034"></a>

## FSourceControlWindowExtenderModule::ShutdownModule

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 35 · prototype

```
void FSourceControlWindowExtenderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102051)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1102035"></a>

## FSourceControlWindowExtenderModule::ExtendMenu

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 38 · prototype

```
void FSourceControlWindowExtenderModule::ExtendMenu()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102053)

<a id="sym-1102036"></a>

## FSourceControlWindowExtenderModule::CanPinActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 40 · function

```
bool FSourceControlWindowExtenderModule::CanPinActors() const
```

AST · строки 40–40

```
40 Возвращает CurrentWorldUnloadedActors.Num() > 0
```

<a id="sym-1102037"></a>

## FSourceControlWindowExtenderModule::PinActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 41 · prototype

```
void FSourceControlWindowExtenderModule::PinActors()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102058)

<a id="sym-1102038"></a>

## FSourceControlWindowExtenderModule::PinActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 42 · prototype

```
void FSourceControlWindowExtenderModule::PinActors(const TArray<FAssetData> & ActorsToPin)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102059)

<a id="sym-1102039"></a>

## FSourceControlWindowExtenderModule::CanSelectActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 43 · function

```
bool FSourceControlWindowExtenderModule::CanSelectActors() const
```

AST · строки 43–43

```
43 Возвращает CurrentWorldLoadedActors.Num() > 0
```

<a id="sym-1102040"></a>

## FSourceControlWindowExtenderModule::SelectActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 44 · prototype

```
void FSourceControlWindowExtenderModule::SelectActors()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102060)

<a id="sym-1102041"></a>

## FSourceControlWindowExtenderModule::SelectActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 45 · prototype

```
void FSourceControlWindowExtenderModule::SelectActors(const TArray<FAssetData> & ActorsToSelect)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102061)

<a id="sym-1102042"></a>

## FSourceControlWindowExtenderModule::BrowseToAssets

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 46 · prototype

```
void FSourceControlWindowExtenderModule::BrowseToAssets()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102062)

<a id="sym-1102043"></a>

## FSourceControlWindowExtenderModule::BrowseToAssets

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 47 · prototype

```
void FSourceControlWindowExtenderModule::BrowseToAssets(const TArray<FAssetData> & Assets)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102063)

<a id="sym-1102044"></a>

## FSourceControlWindowExtenderModule::FocusActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 48 · prototype

```
void FSourceControlWindowExtenderModule::FocusActors(const TArray<FAssetData> & ActorToFocus,bool bSelect)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102065)

<a id="sym-1102045"></a>

## FSourceControlWindowExtenderModule::CanFocusActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 49 · function

```
bool FSourceControlWindowExtenderModule::CanFocusActors() const
```

AST · строки 49–49

```
49 Возвращает CurrentWorldLoadedActors.Num() > 0 || CurrentWorldUnloadedActors.Num() > 0
```

<a id="sym-1102046"></a>

## FSourceControlWindowExtenderModule::FocusActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 50 · prototype

```
void FSourceControlWindowExtenderModule::FocusActors()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102064)

<a id="sym-1102047"></a>

## FSourceControlWindowExtenderModule::OnChangelistFileDoubleClicked

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 52 · prototype

```
void FSourceControlWindowExtenderModule::OnChangelistFileDoubleClicked(const FString & Filename)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102066)

<a id="sym-1102048"></a>

## FSourceControlWindowExtenderModule::GetAssetsFromFilenames

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 54 · prototype

```
void FSourceControlWindowExtenderModule::GetAssetsFromFilenames(const TArray<FString> & Filenames,TArray<FAssetData> & OutNonActorAssets,TArray<FAssetData> & OutCurrentWorldLoadedActors,TArray<FAssetData> & OutCurrentWorldUnloadedActors)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102052)

<a id="sym-1102049"></a>

## IMPLEMENT_MODULE

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FSourceControlWindowExtenderModule,SourceControlWindowExtender)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1102050"></a>

## FSourceControlWindowExtenderModule::StartupModule

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 64 · function

```
void FSourceControlWindowExtenderModule::StartupModule()
```

AST · строки 64–69

```
66 Вызывает ExtendMenu()
68 Записывает в EventHandle значение ISourceControlWindowsModule::Get().OnChangelistFileDoubleClicked().AddRaw(this, &FSourceControlWindowExtenderModule::OnChangelistFileDoubleClicked)
```

<a id="sym-1102051"></a>

## FSourceControlWindowExtenderModule::ShutdownModule

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 71 · function

```
void FSourceControlWindowExtenderModule::ShutdownModule()
```

AST · строки 71–77

```
73 Если (ISourceControlWindowsModule* Module = ISourceControlWindowsModule::TryGet())
75   Вызывает Module->OnChangelistFileDoubleClicked().Remove(EventHandle)
```

<a id="sym-1102052"></a>

## FSourceControlWindowExtenderModule::GetAssetsFromFilenames

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 79 · function

```
void FSourceControlWindowExtenderModule::GetAssetsFromFilenames(const TArray<FString> & Filenames,TArray<FAssetData> & OutNonActorAssets,TArray<FAssetData> & OutCurrentWorldLoadedActors,TArray<FAssetData> & OutCurrentWorldUnloadedActors)
```

AST · строки 79–118

```
81 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
83 Перебор — for (const FString& Filename : Filenames)
85   Объявляет — TArray<FAssetData> OutAssets;
86   Если (SourceControlHelpers::GetAssetData(Filename, OutAssets) && OutAssets.Num() == 1)
88     Объявляет — const FAssetData& AssetData = OutAssets[0];
89     Если (TSubclassOf<AActor> ActorClass = AssetData.GetClass())
91       Если (CurrentWorld && AssetData.GetObjectPathString().StartsWith(CurrentWorld->GetPathName()))
93         Если (AssetData.IsAssetLoaded())
95           Вызывает OutCurrentWorldLoadedActors.Add(AssetData)
97         Иначе
99           Вызывает OutCurrentWorldUnloadedActors.Add(AssetData)
102       Иначе
104         Объявляет — TArray<FAssetData> OutWorldAsset;
105         Объявляет — FString AssetPathName = AssetData.ToSoftObjectPath().GetLongPackageName();
106         Если (SourceControlHelpers::GetAssetDataFromPackage(AssetPathName, OutWorldAsset) && OutWorldAsset.Num() == 1)
108           Вызывает OutNonActorAssets.Add(OutWorldAsset[0])
112     Иначе
114       Вызывает OutNonActorAssets.Add(AssetData)
```

<a id="sym-1102053"></a>

## FSourceControlWindowExtenderModule::ExtendMenu

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 120 · function

```
void FSourceControlWindowExtenderModule::ExtendMenu()
```

AST · строки 120–174

```
122 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("SourceControl.ChangelistContextMenu");
123 Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection("SourceControlWindowExtenderSection", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { if (USourceControlMenuContext* MenuContext = InMenu->FindContext<USourceControlMenuContext>()) { SelectedAssets.Empty(); CurrentWorldLoadedActors.Empty(); CurrentWorldUnloadedActors.Empty(); GetAssetsFromFilenames(MenuContext->SelectedFiles, SelectedAssets, CurrentWorldLoadedActors, CurrentWorldUnloadedActors); auto FindOrAddExtendSection = [InMenu]() -> FToolMenuSection* { FToolMenuSection* ExtendSection = InMenu->FindSection("SourceControlWindowExtender"); if (!ExtendSection) { ExtendSection = &InMenu->AddSection("SourceControlWindowExtender", TAttribute<FText>(), FToolMenuInsert("Source Control", EToolMenuInsertType::After)); ExtendSection->AddSeparator(NAME_None); } return ExtendSection; }; if (CurrentWorldUnloadedActors.Num() > 0 || CurrentWorldLoadedActors.Num() > 0) { FindOrAddExtendSection()->AddSubMenu(TEXT("Actors"), LOCTEXT("ActorSubMenu", "Actors"), FText(), FNewToolMenuChoice(FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(LOCTEXT("PinActors", "Pin"), LOCTEXT("PinActors_Tooltip", "Load actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::PinActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanPinActors))); MenuBuilder.AddMenuEntry(LOCTEXT("SelectActors", "Select"), LOCTEXT("SelectActors_Tooltip", "Select actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::SelectActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanSelectActors))); MenuBuilder.AddMenuEntry(LOCTEXT("FocusActors", "Focus"), LOCTEXT("FocusActors_Tooltip", "Focus actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::FocusActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanFocusActors))); }))); } if (SelectedAssets.Num() > 0) { FindOrAddExtendSection()->AddSubMenu(TEXT("Assets"), LOCTEXT("AssetSubMenu", "Assets"), FText(), FNewToolMenuChoice(FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection(NAME_None); MenuBuilder.AddMenuEntry(LOCTEXT("BrowseToAssets", "Browse to Asset"), LOCTEXT("BrowseToAssets_Tooltip", "Browse to Asset in Content Browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::BrowseToAssets))); MenuBuilder.EndSection(); }))); } } }));
```

<a id="sym-1102054"></a>

## FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 124 · function

```
FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102(UToolMenu* InMenu)
```

Лямбда AST · строки 124–173

```
123 Захват лямбды — [this]
125 Если (USourceControlMenuContext* MenuContext = InMenu->FindContext<USourceControlMenuContext>())
127   Вызывает SelectedAssets.Empty()
128   Вызывает CurrentWorldLoadedActors.Empty()
129   Вызывает CurrentWorldUnloadedActors.Empty()
131   Вызывает GetAssetsFromFilenames(MenuContext->SelectedFiles, SelectedAssets, CurrentWorldLoadedActors, CurrentWorldUnloadedActors)
133   Объявляет — auto FindOrAddExtendSection = [InMenu]() -> FToolMenuSection* { FToolMenuSection* ExtendSection = InMenu->FindSection("SourceControlWindowExtender"); if (!ExtendSection) { ExtendSection = &InMenu->AddSection("SourceControlWindowExtender", TAttribute<FText>(), FToolMenuInsert("Source Control", EToolMenuInsertType::After)); ExtendSection->AddSeparator(NAME_None); } return ExtendSection; };
144   Если (CurrentWorldUnloadedActors.Num() > 0 || CurrentWorldLoadedActors.Num() > 0)
146     Вызывает FindOrAddExtendSection()->AddSubMenu(TEXT("Actors"), LOCTEXT("ActorSubMenu", "Actors"), FText(), FNewToolMenuChoice(FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry(LOCTEXT("PinActors", "Pin"), LOCTEXT("PinActors_Tooltip", "Load actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::PinActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanPinActors))); MenuBuilder.AddMenuEntry(LOCTEXT("SelectActors", "Select"), LOCTEXT("SelectActors_Tooltip", "Select actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::SelectActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanSelectActors))); MenuBuilder.AddMenuEntry(LOCTEXT("FocusActors", "Focus"), LOCTEXT("FocusActors_Tooltip", "Focus actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::FocusActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanFocusActors))); })))
160   Если (SelectedAssets.Num() > 0)
162     Вызывает FindOrAddExtendSection()->AddSubMenu(TEXT("Assets"), LOCTEXT("AssetSubMenu", "Assets"), FText(), FNewToolMenuChoice(FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection(NAME_None); MenuBuilder.AddMenuEntry(LOCTEXT("BrowseToAssets", "Browse to Asset"), LOCTEXT("BrowseToAssets_Tooltip", "Browse to Asset in Content Browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::BrowseToAssets))); MenuBuilder.EndSection(); })))
```

<a id="sym-1102055"></a>

## FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0202

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 134 · function

```
FToolMenuSection * FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0202()
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — [InMenu]
135 Объявляет — FToolMenuSection* ExtendSection = InMenu->FindSection("SourceControlWindowExtender");
136 Если (!ExtendSection)
138   Записывает в ExtendSection значение &InMenu->AddSection("SourceControlWindowExtender", TAttribute<FText>(), FToolMenuInsert("Source Control", EToolMenuInsertType::After))
139   Вызывает ExtendSection->AddSeparator(NAME_None)
141 Возвращает ExtendSection
```

<a id="sym-1102056"></a>

## FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0302

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 150 · function

```
FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 150–157

```
149 Захват лямбды — [this]
151 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("PinActors", "Pin"), LOCTEXT("PinActors_Tooltip", "Load actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::PinActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanPinActors)))
153 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SelectActors", "Select"), LOCTEXT("SelectActors_Tooltip", "Select actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::SelectActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanSelectActors)))
155 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FocusActors", "Focus"), LOCTEXT("FocusActors_Tooltip", "Focus actors"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::FocusActors), FCanExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::CanFocusActors)))
```

<a id="sym-1102057"></a>

## FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0402

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 166 · function

```
FSourceControlWindowExtenderModule::ExtendMenu::__anon588bc01d0102::__anon588bc01d0402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 166–170

```
165 Захват лямбды — [this]
167 Вызывает MenuBuilder.BeginSection(NAME_None)
168 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("BrowseToAssets", "Browse to Asset"), LOCTEXT("BrowseToAssets_Tooltip", "Browse to Asset in Content Browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateRaw(this, &FSourceControlWindowExtenderModule::BrowseToAssets)))
169 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1102058"></a>

## FSourceControlWindowExtenderModule::PinActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 176 · function

```
void FSourceControlWindowExtenderModule::PinActors()
```

Передаёт управление PinActors с аргументами CurrentWorldUnloadedActors. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает PinActors(CurrentWorldUnloadedActors)
```

<a id="sym-1102059"></a>

## FSourceControlWindowExtenderModule::PinActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 181 · function

```
void FSourceControlWindowExtenderModule::PinActors(const TArray<FAssetData> & ActorsToPin)
```

AST · строки 181–202

```
183 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
184 Вызывает check(CurrentWorld)
185 Если (UWorldPartition* WorldPartition = CurrentWorld->GetWorldPartition())
187   Объявляет — TArray<FGuid> ActorGuids;
188   Перебор — for (const FAssetData& ActorToPin : ActorsToPin)
190     Если (TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(ActorToPin))
192       Вызывает ActorGuids.Add(ActorDesc->GetGuid())
196   Если (!ActorGuids.IsEmpty())
198     Вызывает WorldPartition->PinActors(ActorGuids)
199     Вызывает SelectActors(CurrentWorldUnloadedActors)
```

<a id="sym-1102060"></a>

## FSourceControlWindowExtenderModule::SelectActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 204 · function

```
void FSourceControlWindowExtenderModule::SelectActors()
```

Передаёт управление SelectActors с аргументами CurrentWorldLoadedActors. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает SelectActors(CurrentWorldLoadedActors)
```

<a id="sym-1102061"></a>

## FSourceControlWindowExtenderModule::SelectActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 209 · function

```
void FSourceControlWindowExtenderModule::SelectActors(const TArray<FAssetData> & ActorsToSelect)
```

AST · строки 209–231

```
211 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectActorsFromChangelist", "Select Actor(s)"));
212 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
213 Вызывает check(CurrentWorld)
215 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
216 Объявляет — bool bNotify = false;
217 Объявляет — const bool bDeselectBSPSurfs = true;
218 Вызывает GEditor->SelectNone(bNotify, bDeselectBSPSurfs)
220 Перебор — for (const FAssetData& ActorToSelect : ActorsToSelect)
222   Если (AActor* Actor = Cast<AActor>(ActorToSelect.FastGetAsset()))
224     Объявляет — const bool bSelected = true;
225     Вызывает GEditor->SelectActor(Actor, bSelected, bNotify)
229 Записывает в bNotify значение true
230 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(bNotify)
```

<a id="sym-1102062"></a>

## FSourceControlWindowExtenderModule::BrowseToAssets

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 233 · function

```
void FSourceControlWindowExtenderModule::BrowseToAssets()
```

Передаёт управление BrowseToAssets с аргументами SelectedAssets. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает BrowseToAssets(SelectedAssets)
```

<a id="sym-1102063"></a>

## FSourceControlWindowExtenderModule::BrowseToAssets

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 238 · function

```
void FSourceControlWindowExtenderModule::BrowseToAssets(const TArray<FAssetData> & Assets)
```

AST · строки 238–241

```
240 Вызывает GEditor->SyncBrowserToObjects(const_cast<TArray<FAssetData>&>(Assets))
```

<a id="sym-1102064"></a>

## FSourceControlWindowExtenderModule::FocusActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 243 · function

```
void FSourceControlWindowExtenderModule::FocusActors()
```

AST · строки 243–251

```
245 Объявляет — TArray<FAssetData> ActorsToFocus;
246 Вызывает ActorsToFocus.Append(CurrentWorldLoadedActors)
247 Вызывает ActorsToFocus.Append(CurrentWorldUnloadedActors)
249 Объявляет — const bool bSelectActors = false;
250 Вызывает FocusActors(ActorsToFocus, bSelectActors)
```

<a id="sym-1102065"></a>

## FSourceControlWindowExtenderModule::FocusActors

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 253 · function

```
void FSourceControlWindowExtenderModule::FocusActors(const TArray<FAssetData> & ActorsToFocus,bool bSelectActors)
```

AST · строки 253–281

```
255 Объявляет — FBox FocusBounds(EForceInit::ForceInit);
256 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
257 Вызывает check(CurrentWorld)
258 Перебор — for (const FAssetData& ActorToFocus : ActorsToFocus)
260   Если (TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(ActorToFocus))
262     Объявляет — const FBox EditorBounds = ActorDesc->GetEditorBounds();
263     Если (EditorBounds.IsValid)
265       Обновляет FocusBounds операцией += с EditorBounds
270 Если (FocusBounds.IsValid)
272   Объявляет — const bool bActiveViewportOnly = true;
273   Объявляет — const float TimeInSeconds = 0.5f;
274   Вызывает GEditor->MoveViewportCamerasToBox(FocusBounds, bActiveViewportOnly, TimeInSeconds)
277 Если (bSelectActors)
279   Вызывает SelectActors(ActorsToFocus)
```

<a id="sym-1102066"></a>

## FSourceControlWindowExtenderModule::OnChangelistFileDoubleClicked

Source/Editor/SourceControlWindowExtender/Private/SourceControlWindowExtenderModule.cpp, строка 283 · function

```
void FSourceControlWindowExtenderModule::OnChangelistFileDoubleClicked(const FString & Filename)
```

AST · строки 283–305

```
285 Объявляет — TArray<FAssetData> OutNonActorAssets;
286 Объявляет — TArray<FAssetData> OutCurrentWorldLoadedActors;
287 Объявляет — TArray<FAssetData> OutCurrentWorldUnloadedActors;
289 Вызывает GetAssetsFromFilenames({ Filename }, OutNonActorAssets, OutCurrentWorldLoadedActors, OutCurrentWorldUnloadedActors)
291 Если (OutNonActorAssets.Num() > 0)
293   Вызывает BrowseToAssets(OutNonActorAssets)
295 Иначе
295   Если (OutCurrentWorldUnloadedActors.Num() > 0)
297     Объявляет — const bool bSelectActors = false;
298     Вызывает FocusActors(OutCurrentWorldUnloadedActors, bSelectActors)
300   Иначе
300     Если (OutCurrentWorldLoadedActors.Num() > 0)
302       Объявляет — const bool bSelectActors = true;
303       Вызывает FocusActors(OutCurrentWorldLoadedActors, bSelectActors)
```

<a id="sym-1102067"></a>

## ISourceControlWindowExtenderModule::Get

Source/Editor/SourceControlWindowExtender/Public/ISourceControlWindowExtenderModule.h, строка 17 · function

```
ISourceControlWindowExtenderModule & ISourceControlWindowExtenderModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<ISourceControlWindowExtenderModule>("SourceControlWindowExtender")
```

<a id="sym-1102068"></a>

## __anoncb5e1bd40111::CheckoutAndSavePackages

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 32 · function

```
bool __anoncb5e1bd40111::CheckoutAndSavePackages(const TArray<FString> & Files)
```

AST · строки 32–64

```
34 Объявляет — FPackageSourceControlHelper PackageHelper;
35 Объявляет — TArray<FString> PackageNames;
36 Вызывает PackageNames.Reserve(Files.Num())
37 Перебор — for (const FString& Filename : Files)
39   Вызывает PackageNames.Add(UPackageTools::FilenameToPackageName(Filename))
42 Если (PackageHelper.Checkout(PackageNames))
44   Объявляет — TArray<UPackage*> Packages;
45   Вызывает Packages.Reserve(PackageNames.Num())
47   Перебор — for (const FString& PackageName : PackageNames)
49     Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
50     Если (ensure(Package))
52       Вызывает Packages.Add(Package)
54     Иначе
56       Вызывает Packages.Add(UPackageTools::LoadPackage(PackageName))
60   Объявляет — constexpr bool bOnlyDirty = false;
61   Возвращает UEditorLoadingAndSavingUtils::SavePackages(Packages, bOnlyDirty)
63 Возвращает false
```

<a id="sym-1102069"></a>

## SourceControlFileViewColumn::CheckBox::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 67 · function

```
FName SourceControlFileViewColumn::CheckBox::Id()
```

Возвращает результат TEXT с аргументами "CheckBox". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает TEXT("CheckBox")
```

<a id="sym-1102070"></a>

## SourceControlFileViewColumn::Icon::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 69 · function

```
FName SourceControlFileViewColumn::Icon::Id()
```

Возвращает результат TEXT с аргументами "Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–69

```
69 Возвращает TEXT("Icon")
```

<a id="sym-1102071"></a>

## SourceControlFileViewColumn::Icon::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 70 · function

```
FText SourceControlFileViewColumn::Icon::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Name_Icon", "Revision Control Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–70

```
70 Возвращает LOCTEXT("Name_Icon", "Revision Control Status")
```

<a id="sym-1102072"></a>

## SourceControlFileViewColumn::Icon::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 71 · function

```
FText SourceControlFileViewColumn::Icon::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Icon_Column_Tooltip", "Displays the asset/file status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает LOCTEXT("Icon_Column_Tooltip", "Displays the asset/file status")
```

<a id="sym-1102073"></a>

## SourceControlFileViewColumn::Shelve::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 73 · function

```
FName SourceControlFileViewColumn::Shelve::Id()
```

Возвращает результат TEXT с аргументами "Shelve". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает TEXT("Shelve")
```

<a id="sym-1102074"></a>

## SourceControlFileViewColumn::Shelve::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 74 · function

```
FText SourceControlFileViewColumn::Shelve::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Name_Shelve", "Revision Control Shelve". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает LOCTEXT("Name_Shelve", "Revision Control Shelve")
```

<a id="sym-1102075"></a>

## SourceControlFileViewColumn::Shelve::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 75 · function

```
FText SourceControlFileViewColumn::Shelve::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Shelve_Column_Tooltip", "Displays the shelve status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает LOCTEXT("Shelve_Column_Tooltip", "Displays the shelve status")
```

<a id="sym-1102076"></a>

## SourceControlFileViewColumn::Name::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 77 · function

```
FName SourceControlFileViewColumn::Name::Id()
```

Возвращает результат TEXT с аргументами "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает TEXT("Name")
```

<a id="sym-1102077"></a>

## SourceControlFileViewColumn::Name::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 78 · function

```
FText SourceControlFileViewColumn::Name::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column", "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает LOCTEXT("Name_Column", "Name")
```

<a id="sym-1102078"></a>

## SourceControlFileViewColumn::Name::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 79 · function

```
FText SourceControlFileViewColumn::Name::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column_Tooltip", "Displays the asset/file name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–79

```
79 Возвращает LOCTEXT("Name_Column_Tooltip", "Displays the asset/file name")
```

<a id="sym-1102079"></a>

## SourceControlFileViewColumn::Path::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 81 · function

```
FName SourceControlFileViewColumn::Path::Id()
```

Возвращает результат TEXT с аргументами "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает TEXT("Path")
```

<a id="sym-1102080"></a>

## SourceControlFileViewColumn::Path::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 82 · function

```
FText SourceControlFileViewColumn::Path::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column", "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает LOCTEXT("Path_Column", "Path")
```

<a id="sym-1102081"></a>

## SourceControlFileViewColumn::Path::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 83 · function

```
FText SourceControlFileViewColumn::Path::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column_Tooltip", "Displays the asset/file path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает LOCTEXT("Path_Column_Tooltip", "Displays the asset/file path")
```

<a id="sym-1102082"></a>

## SourceControlFileViewColumn::Type::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 85 · function

```
FName SourceControlFileViewColumn::Type::Id()
```

Возвращает результат TEXT с аргументами "Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает TEXT("Type")
```

<a id="sym-1102083"></a>

## SourceControlFileViewColumn::Type::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 86 · function

```
FText SourceControlFileViewColumn::Type::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Type_Column", "Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает LOCTEXT("Type_Column", "Type")
```

<a id="sym-1102084"></a>

## SourceControlFileViewColumn::Type::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 87 · function

```
FText SourceControlFileViewColumn::Type::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Type_Column_Tooltip", "Displays the asset type". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает LOCTEXT("Type_Column_Tooltip", "Displays the asset type")
```

<a id="sym-1102085"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 89 · function

```
FName SourceControlFileViewColumn::LastModifiedTimestamp::Id()
```

Возвращает результат TEXT с аргументами "LastModifiedTimestamp". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–89

```
89 Возвращает TEXT("LastModifiedTimestamp")
```

<a id="sym-1102086"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 90 · function

```
FText SourceControlFileViewColumn::LastModifiedTimestamp::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "LastModifiedTimestamp_Column", "Last Saved". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает LOCTEXT("LastModifiedTimestamp_Column", "Last Saved")
```

<a id="sym-1102087"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 91 · function

```
FText SourceControlFileViewColumn::LastModifiedTimestamp::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "LastMofiedTimestamp_Column_Tooltip", "Displays the last time the file/asset was saved on user hard drive". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает LOCTEXT("LastMofiedTimestamp_Column_Tooltip", "Displays the last time the file/asset was saved on user hard drive")
```

<a id="sym-1102088"></a>

## SourceControlFileViewColumn::CheckedOutByUser::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 93 · function

```
FName SourceControlFileViewColumn::CheckedOutByUser::Id()
```

Возвращает результат TEXT с аргументами "CheckedOutByUser". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает TEXT("CheckedOutByUser")
```

<a id="sym-1102089"></a>

## SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 94 · function

```
FText SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "CheckedOutByUser_Column", "User". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает LOCTEXT("CheckedOutByUser_Column", "User")
```

<a id="sym-1102090"></a>

## SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 95 · function

```
FText SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText()
```

Границы Ctags · строки 95–95

```
95 Возвращает LOCTEXT("CheckedOutByUser_Column_Tooltip", "Displays the other user(s) that checked out the file/asset, if any")
```

<a id="sym-1102091"></a>

## SourceControlFileViewColumn::Changelist::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 97 · function

```
FName SourceControlFileViewColumn::Changelist::Id()
```

Возвращает результат TEXT с аргументами "Changelist". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает TEXT("Changelist")
```

<a id="sym-1102092"></a>

## SourceControlFileViewColumn::Changelist::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 98 · function

```
FText SourceControlFileViewColumn::Changelist::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Changelist_Column", "Changelist". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает LOCTEXT("Changelist_Column", "Changelist")
```

<a id="sym-1102093"></a>

## SourceControlFileViewColumn::Changelist::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 99 · function

```
FText SourceControlFileViewColumn::Changelist::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Changelist_Column_Tooltip", "Displays the changelist the asset/file belongs to, if any". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает LOCTEXT("Changelist_Column_Tooltip", "Displays the changelist the asset/file belongs to, if any")
```

<a id="sym-1102094"></a>

## SourceControlFileViewColumn::Dirty::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 101 · function

```
FName SourceControlFileViewColumn::Dirty::Id()
```

Возвращает результат TEXT с аргументами "Dirty". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает TEXT("Dirty")
```

<a id="sym-1102095"></a>

## SourceControlFileViewColumn::Dirty::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 102 · function

```
FText SourceControlFileViewColumn::Dirty::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Dirty_Column", "Unsaved". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–102

```
102 Возвращает LOCTEXT("Dirty_Column", "Unsaved")
```

<a id="sym-1102096"></a>

## SourceControlFileViewColumn::Dirty::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 103 · function

```
FText SourceControlFileViewColumn::Dirty::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Dirty_Column_Tooltip", "Displays whether the asset/file has unsaved changes". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает LOCTEXT("Dirty_Column_Tooltip", "Displays whether the asset/file has unsaved changes")
```

<a id="sym-1102097"></a>

## SourceControlFileViewColumn::Discard::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 105 · function

```
FName SourceControlFileViewColumn::Discard::Id()
```

Возвращает результат TEXT с аргументами "Discard". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает TEXT("Discard")
```

<a id="sym-1102098"></a>

## SourceControlFileViewColumn::Discard::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 106 · function

```
FText SourceControlFileViewColumn::Discard::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Discard_Column", "Discard Unsaved Changes". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает LOCTEXT("Discard_Column", "Discard Unsaved Changes")
```

<a id="sym-1102099"></a>

## SourceControlFileViewColumn::Discard::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 107 · function

```
FText SourceControlFileViewColumn::Discard::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Discard_Column_Tooltip", "Provides option to discard unsaved changes to an asset/file". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–107

```
107 Возвращает LOCTEXT("Discard_Column_Tooltip", "Provides option to discard unsaved changes to an asset/file")
```

<a id="sym-1102100"></a>

## SourceControlFileViewColumn::GetColumnComparer

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 111 · function

```
TFunction<int32 (const IFileViewTreeItem &,const IFileViewTreeItem &)> SourceControlFileViewColumn::GetColumnComparer(FName ColumnId,EPathFlags PathFlags)
```

AST · строки 111–206

```
113 Если (ColumnId == SourceControlFileViewColumn::CheckBox::Id())
115   Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { ECheckBoxState LhsVal = Lhs.GetCheckBoxState(); ECheckBoxState RhsVal = Rhs.GetCheckBoxState(); return LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1); }
122 Иначе
122   Если (ColumnId == SourceControlFileViewColumn::Icon::Id())
124     Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { int32 LhsVal = Lhs.GetIconSortingPriority(); int32 RhsVal = Rhs.GetIconSortingPriority(); return LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1); }
131   Иначе
131     Если (ColumnId == SourceControlFileViewColumn::Shelve::Id())
133       Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { const IChangelistTreeItem::TreeItemType LhsTreeItemType = Lhs.GetTreeItemType(); const IChangelistTreeItem::TreeItemType RhsTreeItemType = Rhs.GetTreeItemType(); return LhsTreeItemType < RhsTreeItemType ? -1 : (LhsTreeItemType == RhsTreeItemType ? 0 : 1); }
141     Иначе
141       Если (ColumnId == SourceControlFileViewColumn::Name::Id())
143         Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { return UE::ComparisonUtility::CompareNaturalOrder(*Lhs.GetName(), *Rhs.GetName()); }
148       Иначе
148         Если (ColumnId == SourceControlFileViewColumn::Path::Id())
150           Если (PathFlags == EPathFlags::ShowingVersePath)
152             Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { if (Lhs.GetVersePath().IsValid() && Rhs.GetVersePath().IsValid()) { return Lhs.GetVersePath().Compare(Rhs.GetVersePath()); } else if (Lhs.GetVersePath().IsValid()) { return Lhs.GetVersePath().ToString().Compare(Rhs.GetPath()); } else if (Rhs.GetVersePath().IsValid()) { return Lhs.GetPath().Compare(Rhs.GetVersePath().ToString()); } return Lhs.GetPath().Compare(Rhs.GetPath()); }
170           Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { return Lhs.GetPath().Compare(Rhs.GetPath()); }
175         Иначе
175           Если (ColumnId == SourceControlFileViewColumn::Type::Id())
177             Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { return FCString::Stricmp(*Lhs.GetType(), *Rhs.GetType()); }
182           Иначе
182             Если (ColumnId == SourceControlFileViewColumn::LastModifiedTimestamp::Id())
184               Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { const FDateTime& LhsVal = Lhs.GetLastModifiedDateTime(); const FDateTime& RhsVal = Rhs.GetLastModifiedDateTime(); return LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1); }
191             Иначе
191               Если (ColumnId == SourceControlFileViewColumn::CheckedOutByUser::Id())
193                 Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { return FCString::Stricmp(*Lhs.GetCheckedOutBy(), *Rhs.GetCheckedOutBy()); }
198               Иначе
200                 Вызывает checkNoEntry()
201                 Возвращает [](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { return &Lhs < &Rhs ? -1 : (&Lhs == &Rhs ? 0 : 1); }
205 Операция — ;
```

<a id="sym-1102101"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 116 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40202(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 116–120

```
115 Захват лямбды — []
117 Объявляет — ECheckBoxState LhsVal = Lhs.GetCheckBoxState();
118 Объявляет — ECheckBoxState RhsVal = Rhs.GetCheckBoxState();
119 Возвращает LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1)
```

<a id="sym-1102102"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 125 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40302(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 125–129

```
124 Захват лямбды — []
126 Объявляет — int32 LhsVal = Lhs.GetIconSortingPriority();
127 Объявляет — int32 RhsVal = Rhs.GetIconSortingPriority();
128 Возвращает LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1)
```

<a id="sym-1102103"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 134 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40402(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 134–139

```
133 Захват лямбды — []
135 Объявляет — const IChangelistTreeItem::TreeItemType LhsTreeItemType = Lhs.GetTreeItemType();
136 Объявляет — const IChangelistTreeItem::TreeItemType RhsTreeItemType = Rhs.GetTreeItemType();
138 Возвращает LhsTreeItemType < RhsTreeItemType ? -1 : (LhsTreeItemType == RhsTreeItemType ? 0 : 1)
```

<a id="sym-1102104"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 144 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40502(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает UE::ComparisonUtility::CompareNaturalOrder(*Lhs.GetName(), *Rhs.GetName())
```

<a id="sym-1102105"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 153 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40602(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 153–167

```
152 Захват лямбды — []
154 Если (Lhs.GetVersePath().IsValid() && Rhs.GetVersePath().IsValid())
156   Возвращает Lhs.GetVersePath().Compare(Rhs.GetVersePath())
158 Иначе
158   Если (Lhs.GetVersePath().IsValid())
160     Возвращает Lhs.GetVersePath().ToString().Compare(Rhs.GetPath())
162   Иначе
162     Если (Rhs.GetVersePath().IsValid())
164       Возвращает Lhs.GetPath().Compare(Rhs.GetVersePath().ToString())
166 Возвращает Lhs.GetPath().Compare(Rhs.GetPath())
```

<a id="sym-1102106"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 171 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40702(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — []
172 Возвращает Lhs.GetPath().Compare(Rhs.GetPath())
```

<a id="sym-1102107"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 178 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40802(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает FCString::Stricmp(*Lhs.GetType(), *Rhs.GetType())
```

<a id="sym-1102108"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 185 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40902(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 185–189

```
184 Захват лямбды — []
186 Объявляет — const FDateTime& LhsVal = Lhs.GetLastModifiedDateTime();
187 Объявляет — const FDateTime& RhsVal = Rhs.GetLastModifiedDateTime();
188 Возвращает LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1)
```

<a id="sym-1102109"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 194 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40a02(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — []
195 Возвращает FCString::Stricmp(*Lhs.GetCheckedOutBy(), *Rhs.GetCheckedOutBy())
```

<a id="sym-1102110"></a>

## SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 202 · function

```
SourceControlFileViewColumn::GetColumnComparer::__anoncb5e1bd40b02(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Возвращает &Lhs < &Rhs ? -1 : (&Lhs == &Rhs ? 0 : 1)
```

<a id="sym-1102111"></a>

## SourceControlFileViewColumn::GetSortPredicate

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 208 · function

```
TFunction<bool (const IFileViewTreeItem &,const IFileViewTreeItem &)> SourceControlFileViewColumn::GetSortPredicate(EColumnSortMode::Type SortMode,FName ColumnId,EPathFlags PathFlags)
```

AST · строки 208–251

```
210 Объявляет — int32 Sign;
211 Если (SortMode == EColumnSortMode::Ascending)
213   Записывает в Sign значение 1
215 Иначе
215   Если (SortMode == EColumnSortMode::Descending)
217     Записывает в Sign значение -1
219   Иначе
221     Возвращает {}
224 Объявляет — TArray<TFunction<int32(const IFileViewTreeItem&, const IFileViewTreeItem&)>> ColumnComparers;
225 Вызывает ColumnComparers.Reserve(3)
227 Вызывает ColumnComparers.Add(GetColumnComparer(ColumnId, PathFlags))
229 Если (ColumnId != Path::Id())
232   Если (ColumnId != Name::Id())
234     Вызывает ColumnComparers.Add(GetColumnComparer(Name::Id(), PathFlags))
236   Вызывает ColumnComparers.Add(GetColumnComparer(Path::Id(), PathFlags))
239 Возвращает [Sign, ColumnComparers = MoveTemp(ColumnComparers)](const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs) { for (const TFunction<int32(const IFileViewTreeItem&, const IFileViewTreeItem&)>& ColumnComparer : ColumnComparers) { const int32 Result = ColumnComparer(Lhs, Rhs); if (Result != 0) { return Sign * Result < 0; } } return false; }
```

<a id="sym-1102112"></a>

## SourceControlFileViewColumn::GetSortPredicate::__anoncb5e1bd40c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 240 · function

```
SourceControlFileViewColumn::GetSortPredicate::__anoncb5e1bd40c02(const IFileViewTreeItem& Lhs, const IFileViewTreeItem& Rhs)
```

Лямбда AST · строки 240–250

```
239 Захват лямбды — [Sign, ColumnComparers = MoveTemp(ColumnComparers)]
241 Перебор — for (const TFunction<int32(const IFileViewTreeItem&, const IFileViewTreeItem&)>& ColumnComparer : ColumnComparers)
243   Объявляет — const int32 Result = ColumnComparer(Lhs, Rhs);
244   Если (Result != 0)
246     Возвращает Sign * Result < 0
249 Возвращает false
```

<a id="sym-1102113"></a>

## FormatChangelistFileCountText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 254 · function

```
FText FormatChangelistFileCountText(int32 DisplayedCount,int32 TotalCount)
```

AST · строки 254–259

```
256 Возвращает DisplayedCount == TotalCount ? FText::Format(INVTEXT("({0})"), TotalCount) : FText::Format(LOCTEXT("FilterNum", "({0} out of {1})"), DisplayedCount, TotalCount)
```

<a id="sym-1102114"></a>

## SChangelistTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 261 · function

```
void SChangelistTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 261–311

```
263 Записывает в TreeItem значение static_cast<FChangelistTreeItem*>(InArgs._TreeItemToVisualize.Get())
264 Записывает в OnPostDrop значение InArgs._OnPostDrop
266 Вызывает SetToolTipText(GetChangelistDescriptionText())
268 Вызывает STableRow<FChangelistTreeItemPtr>::Construct( STableRow<FChangelistTreeItemPtr>::FArguments() .Style(FAppStyle::Get(), "TableView.Row") .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() // Icon .AutoWidth() [ SNew(SImage) .Image_Lambda([this]() { return (TreeItem != nullptr) ?FAppStyle::GetBrush(TreeItem->ChangelistState->GetSmallIconName()) : FAppStyle::GetBrush("SourceControl.Changelist"); }) ] +SHorizontalBox::Slot() // Changelist number. .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(this, &SChangelistTableRow::GetChangelistText) .HighlightText(InArgs._HighlightText) ] +SHorizontalBox::Slot() // Files count. .Padding(4, 0, 4, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { // Check if the 'Shelved Files' node is currently linked to the tree view. (not filtered out). return FormatChangelistFileCountText(TreeItem->ShelvedChangelistItem->GetParent() ? TreeItem->GetChildren().Num() - 1 : TreeItem->GetChildren().Num(), TreeItem->GetFileCount()); }) ] +SHorizontalBox::Slot() // Description. .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(this, &SChangelistTableRow::GetChangelistDescriptionSingleLineText) .HighlightText(InArgs._HighlightText) ] ], InOwner)
```

<a id="sym-1102115"></a>

## SChangelistTableRow::Construct::__anoncb5e1bd40d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 279 · function

```
SChangelistTableRow::Construct::__anoncb5e1bd40d02()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Возвращает (TreeItem != nullptr) ?FAppStyle::GetBrush(TreeItem->ChangelistState->GetSmallIconName()) : FAppStyle::GetBrush("SourceControl.Changelist")
```

<a id="sym-1102116"></a>

## SChangelistTableRow::Construct::__anoncb5e1bd40e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 297 · function

```
SChangelistTableRow::Construct::__anoncb5e1bd40e02()
```

Лямбда AST · строки 297–300

```
296 Захват лямбды — [this]
299 Возвращает FormatChangelistFileCountText(TreeItem->ShelvedChangelistItem->GetParent() ? TreeItem->GetChildren().Num() - 1 : TreeItem->GetChildren().Num(), TreeItem->GetFileCount())
```

<a id="sym-1102117"></a>

## SChangelistTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 313 · function

```
void SChangelistTableRow::PopulateSearchString(const FChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

AST · строки 313–317

```
315 Вызывает OutStrings.Emplace(Item.GetDisplayText().ToString())
316 Вызывает OutStrings.Emplace(Item.GetDescriptionText().ToString())
```

<a id="sym-1102118"></a>

## SChangelistTableRow::GetChangelistText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 319 · function

```
FText SChangelistTableRow::GetChangelistText() const
```

Возвращает результат TreeItem->GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает TreeItem->GetDisplayText()
```

<a id="sym-1102119"></a>

## SChangelistTableRow::GetChangelistDescriptionText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 324 · function

```
FText SChangelistTableRow::GetChangelistDescriptionText() const
```

Возвращает результат TreeItem->GetDescriptionText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает TreeItem->GetDescriptionText()
```

<a id="sym-1102120"></a>

## SChangelistTableRow::GetChangelistDescriptionSingleLineText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 329 · function

```
FText SChangelistTableRow::GetChangelistDescriptionSingleLineText() const
```

AST · строки 329–333

```
331 Объявляет — using namespace SSourceControlCommon;
332 Возвращает GetSingleLineChangelistDescription(TreeItem->GetDescriptionText(), ESingleLineFlags::NewlineConvertToSpace)
```

<a id="sym-1102121"></a>

## SChangelistTableRow::OnDrop

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 335 · function

```
FReply SChangelistTableRow::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 335–408

```
337 Объявляет — TSharedPtr<FSCCFileDragDropOp> DropOperation = InDragDropEvent.GetOperationAs<FSCCFileDragDropOp>();
338 Если (DropOperation.IsValid())
340   Объявляет — FSourceControlChangelistPtr DestChangelist = TreeItem->ChangelistState->GetChangelist();
341   Вызывает check(DestChangelist.IsValid())
344   Если (!DropOperation->Files.IsEmpty())
346     Объявляет — TArray<FString> Files;
347     Вызывает Algo::Transform(DropOperation->Files, Files, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
349     Вызывает SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(LOCTEXT("Dropping_Files_On_Changelist", "Moving file(s) to the selected changelist..."), [&]() { ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider(); SourceControlProvider.Execute(ISourceControlOperation::Create<FMoveToChangelist>(), DestChangelist, Files, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail); } })); })
366   Иначе
366     Если (!DropOperation->UncontrolledFiles.IsEmpty())
369       Вызывает SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(LOCTEXT("Dropping_Uncontrolled_Files_On_Changelist", "Moving uncontrolled file(s) to the selected changelist..."), [&DropOperation, &DestChangelist]() { FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(DropOperation->UncontrolledFiles, DestChangelist, SSourceControlCommon::OpenConflictDialog); // TODO: Fix MoveFilesToControlledChangelist() to report the possible errors and display a notification. })
377       Вызывает OnPostDrop.ExecuteIfBound()
379     Иначе
379       Если (!DropOperation->OfflineFiles.IsEmpty())
381         Объявляет — const TArray<FString>& Files = DropOperation->OfflineFiles;
382         Вызывает SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(LOCTEXT("Dropping_Files_On_Changelist", "Moving file(s) to the selected changelist..."), [&]() { ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider(); if (!CheckoutAndSavePackages(Files)) { return; } SourceControlProvider.Execute(ISourceControlOperation::Create<FMoveToChangelist>(), DestChangelist, Files, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail); } })); })
407 Возвращает FReply::Handled()
```

<a id="sym-1102122"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd40f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 347 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd40f02(const FSourceControlStateRef& State)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — []
347 Возвращает State->GetFilename()
```

<a id="sym-1102123"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd41002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 350 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd41002()
```

Лямбда AST · строки 350–364

```
349 Захват лямбды — [&]
351 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
352 Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMoveToChangelist>(), DestChangelist, Files, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102124"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd41002::__anoncb5e1bd41102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 354 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd41002::__anoncb5e1bd41102(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 354–363

```
353 Захват лямбды — []
355 Если (InResult == ECommandResult::Succeeded)
357   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success)
359 Иначе
359   Если (InResult == ECommandResult::Failed)
361     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail)
```

<a id="sym-1102125"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd41202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 371 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd41202()
```

Лямбда AST · строки 371–375

```
370 Захват лямбды — [&DropOperation, &DestChangelist]
372 Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(DropOperation->UncontrolledFiles, DestChangelist, SSourceControlCommon::OpenConflictDialog)
```

<a id="sym-1102126"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd41302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 383 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd41302()
```

Лямбда AST · строки 383–403

```
382 Захват лямбды — [&]
384 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
386 Если (!CheckoutAndSavePackages(Files))
388   Завершает вызов без значения
391 Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMoveToChangelist>(), DestChangelist, Files, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102127"></a>

## SChangelistTableRow::OnDrop::__anoncb5e1bd41302::__anoncb5e1bd41402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 393 · function

```
SChangelistTableRow::OnDrop::__anoncb5e1bd41302::__anoncb5e1bd41402(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 393–402

```
392 Захват лямбды — []
394 Если (InResult == ECommandResult::Succeeded)
396   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success)
398 Иначе
398   Если (InResult == ECommandResult::Failed)
400     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Drop_Files_On_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail)
```

<a id="sym-1102128"></a>

## SUncontrolledChangelistTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 411 · function

```
void SUncontrolledChangelistTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 411–455

```
413 Записывает в TreeItem значение static_cast<FUncontrolledChangelistTreeItem*>(InArgs._TreeItemToVisualize.Get())
414 Записывает в OnPostDrop значение InArgs._OnPostDrop
416 Объявляет — const FSlateBrush* IconBrush = (TreeItem != nullptr) ? FAppStyle::GetBrush(TreeItem->UncontrolledChangelistState->GetSmallIconName()) : FAppStyle::GetBrush("SourceControl.Changelist");
420 Вызывает SetToolTipText(GetChangelistText())
422 Вызывает STableRow<FChangelistTreeItemPtr>::Construct( STableRow<FChangelistTreeItemPtr>::FArguments() .Style(FAppStyle::Get(), "TableView.Row") .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(IconBrush) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SUncontrolledChangelistTableRow::GetChangelistText) .HighlightText(InArgs._HighlightText) ] +SHorizontalBox::Slot() // Files/Offline file count. .Padding(4, 0, 4, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return FormatChangelistFileCountText(TreeItem->GetChildren().Num(), TreeItem->GetFileCount()); }) ] ], InOwner)
```

<a id="sym-1102129"></a>

## SUncontrolledChangelistTableRow::Construct::__anoncb5e1bd41502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 450 · function

```
SUncontrolledChangelistTableRow::Construct::__anoncb5e1bd41502()
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [this]
451 Возвращает FormatChangelistFileCountText(TreeItem->GetChildren().Num(), TreeItem->GetFileCount())
```

<a id="sym-1102130"></a>

## SUncontrolledChangelistTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 457 · function

```
void SUncontrolledChangelistTableRow::PopulateSearchString(const FUncontrolledChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

AST · строки 457–460

```
459 Вызывает OutStrings.Emplace(Item.GetDisplayText().ToString())
```

<a id="sym-1102131"></a>

## SUncontrolledChangelistTableRow::GetChangelistText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 462 · function

```
FText SUncontrolledChangelistTableRow::GetChangelistText() const
```

Возвращает результат TreeItem->GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает TreeItem->GetDisplayText()
```

<a id="sym-1102132"></a>

## SUncontrolledChangelistTableRow::OnDrop

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 468 · function

```
FReply SUncontrolledChangelistTableRow::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 468–502

```
470 Объявляет — TSharedPtr<FSCCFileDragDropOp> Operation = InDragDropEvent.GetOperationAs<FSCCFileDragDropOp>();
472 Если (Operation.IsValid())
474   Если (Operation->OfflineFiles.IsEmpty())
476     Вызывает SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(LOCTEXT("Drag_File_To_Uncontrolled_Changelist", "Moving file(s) to the selected uncontrolled changelists..."), [this, &Operation]() { FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(Operation->Files, Operation->UncontrolledFiles, TreeItem->UncontrolledChangelistState->Changelist); })
483   Иначе
485     Объявляет — const TArray<FString>& Files = Operation->OfflineFiles;
486     Если (!CheckoutAndSavePackages(Files))
488       Возвращает FReply::Unhandled()
491     Вызывает SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(LOCTEXT("Drag_File_To_Uncontrolled_Changelist", "Moving file(s) to the selected uncontrolled changelists..."), [this, &Files]() { FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(Files, TreeItem->UncontrolledChangelistState->Changelist); })
498   Вызывает OnPostDrop.ExecuteIfBound()
501 Возвращает FReply::Handled()
```

<a id="sym-1102133"></a>

## SUncontrolledChangelistTableRow::OnDrop::__anoncb5e1bd41602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 478 · function

```
SUncontrolledChangelistTableRow::OnDrop::__anoncb5e1bd41602()
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [this, &Operation]
479 Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(Operation->Files, Operation->UncontrolledFiles, TreeItem->UncontrolledChangelistState->Changelist)
```

<a id="sym-1102134"></a>

## SUncontrolledChangelistTableRow::OnDrop::__anoncb5e1bd41702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 493 · function

```
SUncontrolledChangelistTableRow::OnDrop::__anoncb5e1bd41702()
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [this, &Files]
494 Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(Files, TreeItem->UncontrolledChangelistState->Changelist)
```

<a id="sym-1102135"></a>

## SUnsavedAssetsTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 504 · function

```
void SUnsavedAssetsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 504–535

```
506 Вызывает STableRow<FChangelistTreeItemPtr>::Construct( STableRow<FChangelistTreeItemPtr>::FArguments() .Style(FAppStyle::Get(), "TableView.Row") .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Assets.Unsaved")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SourceControl_Unsaved", "Unsaved")) ] +SHorizontalBox::Slot() // Files/Offline file count. .Padding(4, 0, 4, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([] { return FText::Format(FText::FromString("({0})"), FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum()); }) ] ], InOwner)
```

<a id="sym-1102136"></a>

## SUnsavedAssetsTableRow::Construct::__anoncb5e1bd41802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 532 · function

```
SUnsavedAssetsTableRow::Construct::__anoncb5e1bd41802
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — []
532 Возвращает FText::Format(FText::FromString("({0})"), FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum())
```

<a id="sym-1102137"></a>

## SFileTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 538 · function

```
void SFileTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 538–550

```
540 Записывает в TreeItem значение static_cast<FFileTreeItem*>(InArgs._TreeItemToVisualize.Get())
542 Записывает в HighlightText значение InArgs._HighlightText
544 Записывает в PathFlags значение InArgs._PathFlags
546 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .ShowSelection(true);
549 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-1102138"></a>

## SFileTableRow::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 552 · function

```
TSharedRef<SWidget> SFileTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 552–642

```
554 Объявляет — auto ConstructPaddedWidget = [](const TSharedRef<SWidget>& Widget) { TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox); HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ Widget ]; return HorizontalBox; };
570 Если (ColumnId == SourceControlFileViewColumn::CheckBox::Id())
572   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10.0f, 3.0f, 6.0f, 3.0f)) [ SNew(SCheckBox) .IsChecked(this, &SFileTableRow::GetCheckBoxState) .OnCheckStateChanged(this, &SFileTableRow::SetCheckBoxState) ]
581 Иначе
581   Если (ColumnId == SourceControlFileViewColumn::Icon::Id())
583     Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .HAlign(HAlign_Center) [ SSourceControlCommon::GetSCCStatusWidget(TreeItem->FileState) ]
590   Иначе
590     Если (ColumnId == SourceControlFileViewColumn::Shelve::Id())
592       Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .HAlign(HAlign_Center) [ SSourceControlCommon::GetSCCShelveWidget(TreeItem->IsShelved()) ]
599     Иначе
599       Если (ColumnId == SourceControlFileViewColumn::Name::Id())
601         Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(this, &SFileTableRow::GetDisplayName) .ToolTipText(this, &SFileTableRow::GetDisplayName) .HighlightText(HighlightText);
605         Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
607       Иначе
607         Если (ColumnId == SourceControlFileViewColumn::Path::Id())
609           Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(this, &SFileTableRow::GetDisplayPath) .ToolTipText(this, &SFileTableRow::GetFilename) .HighlightText(HighlightText);
613           Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
615         Иначе
615           Если (ColumnId == SourceControlFileViewColumn::Type::Id())
617             Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(this, &SFileTableRow::GetDisplayType) .ToolTipText(this, &SFileTableRow::GetDisplayType) .ColorAndOpacity(this, &SFileTableRow::GetDisplayColor) .HighlightText(HighlightText);
622             Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
624           Иначе
624             Если (ColumnId == SourceControlFileViewColumn::LastModifiedTimestamp::Id())
626               Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .ToolTipText(this, &SFileTableRow::GetLastModifiedTimestamp) .Text(this, &SFileTableRow::GetLastModifiedTimestamp);
629               Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
631             Иначе
631               Если (ColumnId == SourceControlFileViewColumn::CheckedOutByUser::Id())
633                 Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .ToolTipText(this, &SFileTableRow::GetCheckedOutByUser) .Text(this, &SFileTableRow::GetCheckedOutByUser);
636                 Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
638               Иначе
640                 Возвращает SNullWidget::NullWidget
```

<a id="sym-1102139"></a>

## SFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 556 · function

```
SFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41902(const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 556–568

```
555 Захват лямбды — []
557 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
559 Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ Widget ]
567 Возвращает HorizontalBox
```

<a id="sym-1102140"></a>

## SFileTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 644 · function

```
void SFileTableRow::PopulateSearchString(const FFileTreeItem & Item,SourceControlFileViewColumn::EPathFlags PathFlags,TArray<FString> & OutStrings)
```

AST · строки 644–658

```
646 Вызывает OutStrings.Emplace(Item.GetAssetName().ToString())
647 Если (EnumHasAnyFlags(PathFlags, SourceControlFileViewColumn::EPathFlags::ShowingVersePath) && Item.GetVersePath().IsValid())
649   Вызывает OutStrings.Emplace(Item.GetAssetVersePath().ToString())
651 Иначе
653   Вызывает OutStrings.Emplace(Item.GetAssetPath().ToString())
655 Вызывает OutStrings.Emplace(Item.GetAssetType().ToString())
656 Вызывает OutStrings.Emplace(Item.GetLastModifiedTimestamp().ToString())
657 Вызывает OutStrings.Emplace(Item.GetCheckedOutByUser().ToString())
```

<a id="sym-1102141"></a>

## SFileTableRow::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 660 · function

```
ECheckBoxState SFileTableRow::GetCheckBoxState() const
```

Возвращает результат TreeItem->GetCheckBoxState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает TreeItem->GetCheckBoxState()
```

<a id="sym-1102142"></a>

## SFileTableRow::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 665 · function

```
void SFileTableRow::SetCheckBoxState(ECheckBoxState NewState)
```

Передаёт управление TreeItem->SetCheckBoxState с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает TreeItem->SetCheckBoxState(NewState)
```

<a id="sym-1102143"></a>

## SFileTableRow::GetDisplayName

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 670 · function

```
FText SFileTableRow::GetDisplayName() const
```

Возвращает результат TreeItem->GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает TreeItem->GetAssetName()
```

<a id="sym-1102144"></a>

## SFileTableRow::GetFilename

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 675 · function

```
FText SFileTableRow::GetFilename() const
```

Возвращает результат TreeItem->GetFileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает TreeItem->GetFileName()
```

<a id="sym-1102145"></a>

## SFileTableRow::GetDisplayPath

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 680 · function

```
FText SFileTableRow::GetDisplayPath() const
```

AST · строки 680–687

```
682 Если (EnumHasAnyFlags(PathFlags.Get(SourceControlFileViewColumn::EPathFlags::Default), SourceControlFileViewColumn::EPathFlags::ShowingVersePath) && TreeItem->GetVersePath().IsValid())
684   Возвращает TreeItem->GetAssetVersePath()
686 Возвращает TreeItem->GetAssetPath()
```

<a id="sym-1102146"></a>

## SFileTableRow::GetDisplayType

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 689 · function

```
FText SFileTableRow::GetDisplayType() const
```

Возвращает результат TreeItem->GetAssetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает TreeItem->GetAssetType()
```

<a id="sym-1102147"></a>

## SFileTableRow::GetDisplayColor

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 694 · function

```
FSlateColor SFileTableRow::GetDisplayColor() const
```

Возвращает результат TreeItem->GetAssetTypeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает TreeItem->GetAssetTypeColor()
```

<a id="sym-1102148"></a>

## SFileTableRow::GetLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 699 · function

```
FText SFileTableRow::GetLastModifiedTimestamp() const
```

Возвращает результат TreeItem->GetLastModifiedTimestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает TreeItem->GetLastModifiedTimestamp()
```

<a id="sym-1102149"></a>

## SFileTableRow::GetCheckedOutByUser

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 704 · function

```
FText SFileTableRow::GetCheckedOutByUser() const
```

Возвращает результат TreeItem->GetCheckedOutByUser без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает TreeItem->GetCheckedOutByUser()
```

<a id="sym-1102150"></a>

## SFileTableRow::OnDragEnter

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 709 · function

```
void SFileTableRow::OnDragEnter(FGeometry const & InGeometry,FDragDropEvent const & InDragDropEvent)
```

AST · строки 709–713

```
711 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = InDragDropEvent.GetOperation();
712 Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
```

<a id="sym-1102151"></a>

## SFileTableRow::OnDragLeave

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 715 · function

```
void SFileTableRow::OnDragLeave(FDragDropEvent const & InDragDropEvent)
```

AST · строки 715–719

```
717 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = InDragDropEvent.GetOperation();
718 Вызывает DragOperation->SetCursorOverride(EMouseCursor::None)
```

<a id="sym-1102152"></a>

## SShelvedFilesTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 722 · function

```
void SShelvedFilesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 722–760

```
724 Записывает в TreeItem значение static_cast<FShelvedChangelistTreeItem*>(InArgs._TreeItemToVisualize.Get())
726 Вызывает STableRow<FChangelistTreeItemPtr>::Construct( STableRow<FChangelistTreeItemPtr>::FArguments() .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5, 0, 0, 0) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.ShelvedChangelist")) ] +SHorizontalBox::Slot() .Padding(2.0f, 1.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this](){ return TreeItem->GetDisplayText(); }) .HighlightText(InArgs._HighlightText) ] +SHorizontalBox::Slot() // Shelved file count. .Padding(4, 0, 4, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return FormatChangelistFileCountText(TreeItem->GetChildren().Num(), static_cast<const FChangelistTreeItem*>(TreeItem->GetParent().Get())->GetShelvedFileCount()); }) ] ], InOwnerTableView)
```

<a id="sym-1102153"></a>

## SShelvedFilesTableRow::Construct::__anoncb5e1bd41a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 745 · function

```
SShelvedFilesTableRow::Construct::__anoncb5e1bd41a02()
```

Лямбда AST · строки 745–745

```
745 Захват лямбды — [this]
745 Возвращает TreeItem->GetDisplayText()
```

<a id="sym-1102154"></a>

## SShelvedFilesTableRow::Construct::__anoncb5e1bd41b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 754 · function

```
SShelvedFilesTableRow::Construct::__anoncb5e1bd41b02()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [this]
755 Возвращает FormatChangelistFileCountText(TreeItem->GetChildren().Num(), static_cast<const FChangelistTreeItem*>(TreeItem->GetParent().Get())->GetShelvedFileCount())
```

<a id="sym-1102155"></a>

## SShelvedFilesTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 762 · function

```
void SShelvedFilesTableRow::PopulateSearchString(const FShelvedChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

AST · строки 762–765

```
764 Вызывает OutStrings.Emplace(Item.GetDisplayText().ToString())
```

<a id="sym-1102156"></a>

## SOfflineFileTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 768 · function

```
void SOfflineFileTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 768–778

```
770 Записывает в TreeItem значение static_cast<FOfflineFileTreeItem*>(InArgs._TreeItemToVisualize.Get())
771 Записывает в HighlightText значение InArgs._HighlightText
772 Записывает в PathFlags значение InArgs._PathFlags
774 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .ShowSelection(true);
777 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-1102157"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 780 · function

```
TSharedRef<SWidget> SOfflineFileTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 780–956

```
782 Объявляет — auto ConstructPaddedWidget = [](const TSharedRef<SWidget>& Widget) { TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox); HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ Widget ]; return HorizontalBox; };
798 Если (ColumnId == SourceControlFileViewColumn::CheckBox::Id())
800   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10.0f, 3.0f, 6.0f, 3.0f)) [ SNew(SCheckBox) .IsChecked(this, &SOfflineFileTableRow::GetCheckBoxState) .OnCheckStateChanged(this, &SOfflineFileTableRow::SetCheckBoxState) ]
809 Иначе
809   Если (ColumnId == SourceControlFileViewColumn::Icon::Id())
811     Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(FName("SourceControl.OfflineFile_Small"))) ]
820 Если (ColumnId == SourceControlFileViewColumn::Shelve::Id())
822   Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .HAlign(HAlign_Center) [ SNullWidget::NullWidget ]
829 Иначе
829   Если (ColumnId == SourceControlFileViewColumn::Name::Id())
831     Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .ToolTipText(this, &SOfflineFileTableRow::GetDisplayName) .Text(this, &SOfflineFileTableRow::GetDisplayName) .HighlightText(HighlightText);
835     Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
837   Иначе
837     Если (ColumnId == SourceControlFileViewColumn::Path::Id())
839       Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(this, &SOfflineFileTableRow::GetDisplayPath) .ToolTipText(this, &SOfflineFileTableRow::GetFilename) .HighlightText(HighlightText);
843       Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
845     Иначе
845       Если (ColumnId == SourceControlFileViewColumn::Type::Id())
847         Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(this, &SOfflineFileTableRow::GetDisplayType) .ToolTipText(this, &SOfflineFileTableRow::GetDisplayType) .ColorAndOpacity(this, &SOfflineFileTableRow::GetDisplayColor) .HighlightText(HighlightText);
852         Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
854       Иначе
854         Если (ColumnId == SourceControlFileViewColumn::LastModifiedTimestamp::Id())
856           Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .ToolTipText(this, &SOfflineFileTableRow::GetLastModifiedTimestamp) .Text(this, &SOfflineFileTableRow::GetLastModifiedTimestamp);
859           Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
861         Иначе
861           Если (ColumnId == SourceControlFileViewColumn::CheckedOutByUser::Id())
863             Объявляет — TSharedPtr<SWidget> Widget = SNew(STextBlock) .Text(FText::GetEmpty());
865             Возвращает ConstructPaddedWidget(Widget.ToSharedRef())
867           Иначе
867             Если (ColumnId == SourceControlFileViewColumn::Dirty::Id())
869               Если (FUnsavedAssetsTrackerModule::Get().IsAssetUnsaved(GetFilename().ToString()))
871                 Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(FName("SourceControl.OfflineFile_Small"))) ]
879               Возвращает SNew(SBox) .WidthOverride(16)
882             Иначе
882               Если (ColumnId == SourceControlFileViewColumn::Discard::Id())
884                 Объявляет — const FString& Filename = TreeItem->GetFullPathname();
885                 Если (!FUnsavedAssetsTrackerModule::Get().IsAssetUnsaved(Filename))
887                   Возвращает SNew(SBox) .WidthOverride(16)
891                 Объявляет — TSharedRef<SWidgetSwitcher> DiscardSwitcher = SNew(SWidgetSwitcher);
893                 Объявляет — TSharedRef<SImage> DiscardButton = SNew(SImage) .DesiredSizeOverride(FVector2D{ 16.0f }) .Image(FAppStyle::Get().GetBrush("Icons.XCircle")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .OnMouseButtonDown_Lambda([this, DiscardSwitcher] (const FGeometry&, const FPointerEvent&) -> FReply { // Normalize packagenames and filenames FString PackageName; if (FPackageName::TryConvertFilenameToLongPackageName(TreeItem->GetFullPathname(), PackageName)) { // Validate we have a saved map if (UPackage* Package = FindPackage(nullptr, *PackageName)) { UPackage* LevelPackage = Package->GetOutermost(); if (LevelPackage == GetTransientPackage() || LevelPackage->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(LevelPackage->GetName())) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DiscardUnsavedChangesSaveMap", "You need to save the level before discarding unsaved changes.")); return FReply::Handled(); } } } DiscardSwitcher->SetActiveWidgetIndex(1); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { TArray<FString> Filenames { TreeItem->GetFullPathname() }; const bool bAllowReloadWorld = true; const bool bInteractive = false; USourceControlHelpers::ApplyOperationAndReloadPackages( Filenames, [](const TArray<FString>&) -> bool { return true; }, bAllowReloadWorld, bInteractive ); }); return FReply::Handled(); });
935                 Операция — DiscardSwitcher->AddSlot()[ DiscardButton ]
938                 Операция — DiscardSwitcher->AddSlot()[ SNew(SCircularThrobber) .Radius(7.5f) ]
943                 Возвращает SNew(SBox) .WidthOverride(16) // Small Icons are usually 16x16 .Padding(FMargin{1, 0}) .ToolTipText(LOCTEXT("UnsavedAsset_DiscardChanges", "Discard unsaved changes")) [ DiscardSwitcher ]
952               Иначе
954                 Возвращает SNullWidget::NullWidget
```

<a id="sym-1102158"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 784 · function

```
SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41c02(const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 784–796

```
783 Захват лямбды — []
785 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
787 Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ Widget ]
795 Возвращает HorizontalBox
```

<a id="sym-1102159"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 898 · function

```
FReply SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 898–933

```
897 Захват лямбды — [this, DiscardSwitcher]
900 Объявляет — FString PackageName;
901 Если (FPackageName::TryConvertFilenameToLongPackageName(TreeItem->GetFullPathname(), PackageName))
904   Если (UPackage* Package = FindPackage(nullptr, *PackageName))
906     Объявляет — UPackage* LevelPackage = Package->GetOutermost();
907     Если (LevelPackage == GetTransientPackage() || LevelPackage->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(LevelPackage->GetName()))
911       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DiscardUnsavedChangesSaveMap", "You need to save the level before discarding unsaved changes."))
912       Возвращает FReply::Handled()
917 Вызывает DiscardSwitcher->SetActiveWidgetIndex(1)
918 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { TArray<FString> Filenames { TreeItem->GetFullPathname() }; const bool bAllowReloadWorld = true; const bool bInteractive = false; USourceControlHelpers::ApplyOperationAndReloadPackages( Filenames, [](const TArray<FString>&) -> bool { return true; }, bAllowReloadWorld, bInteractive ); })
932 Возвращает FReply::Handled()
```

<a id="sym-1102160"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02::__anoncb5e1bd41e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 920 · function

```
SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02::__anoncb5e1bd41e02
```

Лямбда AST · строки 920–930

```
919 Захват лямбды — [this]
921 Объявляет — TArray<FString> Filenames { TreeItem->GetFullPathname() };
922 Объявляет — const bool bAllowReloadWorld = true;
923 Объявляет — const bool bInteractive = false;
924 Вызывает USourceControlHelpers::ApplyOperationAndReloadPackages( Filenames, [](const TArray<FString>&) -> bool { return true; }, bAllowReloadWorld, bInteractive )
```

<a id="sym-1102161"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02::__anoncb5e1bd41e02::__anoncb5e1bd41f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 926 · function

```
bool SOfflineFileTableRow::GenerateWidgetForColumn::__anoncb5e1bd41d02::__anoncb5e1bd41e02::__anoncb5e1bd41f02(const TArray<FString>&)
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — []
926 Возвращает true
```

<a id="sym-1102162"></a>

## SOfflineFileTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 958 · function

```
void SOfflineFileTableRow::PopulateSearchString(const FOfflineFileTreeItem & Item,SourceControlFileViewColumn::EPathFlags PathFlags,TArray<FString> & OutStrings)
```

AST · строки 958–971

```
960 Вызывает OutStrings.Emplace(Item.GetDisplayName().ToString())
961 Если (EnumHasAnyFlags(PathFlags, SourceControlFileViewColumn::EPathFlags::ShowingVersePath) && Item.GetVersePath().IsValid())
963   Вызывает OutStrings.Emplace(Item.GetDisplayVersePath().ToString())
965 Иначе
967   Вызывает OutStrings.Emplace(Item.GetDisplayPath().ToString())
969 Вызывает OutStrings.Emplace(Item.GetDisplayType().ToString())
970 Вызывает OutStrings.Emplace(Item.GetLastModifiedTimestamp().ToString())
```

<a id="sym-1102163"></a>

## SOfflineFileTableRow::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 973 · function

```
ECheckBoxState SOfflineFileTableRow::GetCheckBoxState() const
```

Возвращает результат TreeItem->GetCheckBoxState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает TreeItem->GetCheckBoxState()
```

<a id="sym-1102164"></a>

## SOfflineFileTableRow::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 978 · function

```
void SOfflineFileTableRow::SetCheckBoxState(ECheckBoxState NewState)
```

Передаёт управление TreeItem->SetCheckBoxState с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 978–981

```
980 Вызывает TreeItem->SetCheckBoxState(NewState)
```

<a id="sym-1102165"></a>

## SOfflineFileTableRow::GetDisplayName

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 983 · function

```
FText SOfflineFileTableRow::GetDisplayName() const
```

Возвращает результат TreeItem->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает TreeItem->GetDisplayName()
```

<a id="sym-1102166"></a>

## SOfflineFileTableRow::GetFilename

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 988 · function

```
FText SOfflineFileTableRow::GetFilename() const
```

Возвращает результат TreeItem->GetDisplayFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает TreeItem->GetDisplayFilename()
```

<a id="sym-1102167"></a>

## SOfflineFileTableRow::GetDisplayPath

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 993 · function

```
FText SOfflineFileTableRow::GetDisplayPath() const
```

AST · строки 993–1000

```
995 Если (EnumHasAnyFlags(PathFlags.Get(SourceControlFileViewColumn::EPathFlags::Default), SourceControlFileViewColumn::EPathFlags::ShowingVersePath) && TreeItem->GetVersePath().IsValid())
997   Возвращает TreeItem->GetDisplayVersePath()
999 Возвращает TreeItem->GetDisplayPath()
```

<a id="sym-1102168"></a>

## SOfflineFileTableRow::GetDisplayType

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 1002 · function

```
FText SOfflineFileTableRow::GetDisplayType() const
```

Возвращает результат TreeItem->GetDisplayType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1002–1005

```
1004 Возвращает TreeItem->GetDisplayType()
```

<a id="sym-1102169"></a>

## SOfflineFileTableRow::GetDisplayColor

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 1007 · function

```
FSlateColor SOfflineFileTableRow::GetDisplayColor() const
```

Возвращает результат TreeItem->GetDisplayColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1010

```
1009 Возвращает TreeItem->GetDisplayColor()
```

<a id="sym-1102170"></a>

## SOfflineFileTableRow::GetLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 1012 · function

```
FText SOfflineFileTableRow::GetLastModifiedTimestamp() const
```

Возвращает результат TreeItem->GetLastModifiedTimestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает TreeItem->GetLastModifiedTimestamp()
```

<a id="sym-1102171"></a>

## SOfflineFileTableRow::OnDragEnter

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 1017 · function

```
void SOfflineFileTableRow::OnDragEnter(FGeometry const & InGeometry,FDragDropEvent const & InDragDropEvent)
```

AST · строки 1017–1021

```
1019 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = InDragDropEvent.GetOperation();
1020 Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
```

<a id="sym-1102172"></a>

## SOfflineFileTableRow::OnDragLeave

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.cpp, строка 1023 · function

```
void SOfflineFileTableRow::OnDragLeave(FDragDropEvent const & InDragDropEvent)
```

AST · строки 1023–1027

```
1025 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = InDragDropEvent.GetOperation();
1026 Вызывает DragOperation->SetCursorOverride(EMouseCursor::None)
```

<a id="sym-1102173"></a>

## SourceControlFileViewColumn::CheckBox::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 20 · prototype

```
FName SourceControlFileViewColumn::CheckBox::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102069)

<a id="sym-1102174"></a>

## SourceControlFileViewColumn::Icon::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 26 · prototype

```
FName SourceControlFileViewColumn::Icon::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102070)

<a id="sym-1102175"></a>

## SourceControlFileViewColumn::Icon::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 27 · prototype

```
FText SourceControlFileViewColumn::Icon::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102071)

<a id="sym-1102176"></a>

## SourceControlFileViewColumn::Icon::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 28 · prototype

```
FText SourceControlFileViewColumn::Icon::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102072)

<a id="sym-1102177"></a>

## SourceControlFileViewColumn::Shelve::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 34 · prototype

```
FName SourceControlFileViewColumn::Shelve::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102073)

<a id="sym-1102178"></a>

## SourceControlFileViewColumn::Shelve::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 35 · prototype

```
FText SourceControlFileViewColumn::Shelve::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102074)

<a id="sym-1102179"></a>

## SourceControlFileViewColumn::Shelve::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 36 · prototype

```
FText SourceControlFileViewColumn::Shelve::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102075)

<a id="sym-1102180"></a>

## SourceControlFileViewColumn::Name::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 42 · prototype

```
FName SourceControlFileViewColumn::Name::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102076)

<a id="sym-1102181"></a>

## SourceControlFileViewColumn::Name::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 43 · prototype

```
FText SourceControlFileViewColumn::Name::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102077)

<a id="sym-1102182"></a>

## SourceControlFileViewColumn::Name::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 44 · prototype

```
FText SourceControlFileViewColumn::Name::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102078)

<a id="sym-1102183"></a>

## SourceControlFileViewColumn::Path::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 50 · prototype

```
FName SourceControlFileViewColumn::Path::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102079)

<a id="sym-1102184"></a>

## SourceControlFileViewColumn::Path::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 51 · prototype

```
FText SourceControlFileViewColumn::Path::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102080)

<a id="sym-1102185"></a>

## SourceControlFileViewColumn::Path::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 52 · prototype

```
FText SourceControlFileViewColumn::Path::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102081)

<a id="sym-1102186"></a>

## SourceControlFileViewColumn::Type::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 58 · prototype

```
FName SourceControlFileViewColumn::Type::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102082)

<a id="sym-1102187"></a>

## SourceControlFileViewColumn::Type::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 59 · prototype

```
FText SourceControlFileViewColumn::Type::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102083)

<a id="sym-1102188"></a>

## SourceControlFileViewColumn::Type::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 60 · prototype

```
FText SourceControlFileViewColumn::Type::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102084)

<a id="sym-1102189"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 66 · prototype

```
FName SourceControlFileViewColumn::LastModifiedTimestamp::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102085)

<a id="sym-1102190"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 67 · prototype

```
FText SourceControlFileViewColumn::LastModifiedTimestamp::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102086)

<a id="sym-1102191"></a>

## SourceControlFileViewColumn::LastModifiedTimestamp::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 68 · prototype

```
FText SourceControlFileViewColumn::LastModifiedTimestamp::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102087)

<a id="sym-1102192"></a>

## SourceControlFileViewColumn::CheckedOutByUser::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 74 · prototype

```
FName SourceControlFileViewColumn::CheckedOutByUser::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102088)

<a id="sym-1102193"></a>

## SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 75 · prototype

```
FText SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102089)

<a id="sym-1102194"></a>

## SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 76 · prototype

```
FText SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102090)

<a id="sym-1102195"></a>

## SourceControlFileViewColumn::Changelist::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 82 · prototype

```
FName SourceControlFileViewColumn::Changelist::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102091)

<a id="sym-1102196"></a>

## SourceControlFileViewColumn::Changelist::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 83 · prototype

```
FText SourceControlFileViewColumn::Changelist::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102092)

<a id="sym-1102197"></a>

## SourceControlFileViewColumn::Changelist::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 84 · prototype

```
FText SourceControlFileViewColumn::Changelist::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102093)

<a id="sym-1102198"></a>

## SourceControlFileViewColumn::Dirty::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 90 · prototype

```
FName SourceControlFileViewColumn::Dirty::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102094)

<a id="sym-1102199"></a>

## SourceControlFileViewColumn::Dirty::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 91 · prototype

```
FText SourceControlFileViewColumn::Dirty::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102095)

<a id="sym-1102200"></a>

## SourceControlFileViewColumn::Dirty::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 92 · prototype

```
FText SourceControlFileViewColumn::Dirty::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102096)

<a id="sym-1102201"></a>

## SourceControlFileViewColumn::Discard::Id

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 98 · prototype

```
FName SourceControlFileViewColumn::Discard::Id()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102097)

<a id="sym-1102202"></a>

## SourceControlFileViewColumn::Discard::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 99 · prototype

```
FText SourceControlFileViewColumn::Discard::GetDisplayText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102098)

<a id="sym-1102203"></a>

## SourceControlFileViewColumn::Discard::GetToolTipText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 100 · prototype

```
FText SourceControlFileViewColumn::Discard::GetToolTipText()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102099)

<a id="sym-1102204"></a>

## SourceControlFileViewColumn::ENUM_CLASS_FLAGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 110 · prototype

```
SourceControlFileViewColumn::ENUM_CLASS_FLAGS(EPathFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1102205"></a>

## SourceControlFileViewColumn::GetSortPredicate

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 114 · prototype

```
TFunction<bool (const IFileViewTreeItem &,const IFileViewTreeItem &)> SourceControlFileViewColumn::GetSortPredicate(EColumnSortMode::Type,FName ColumnId,EPathFlags PathFlags)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102111)

<a id="sym-1102206"></a>

## SChangelistTableRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 122 · function

```
SChangelistTableRow::SLATE_BEGIN_ARGS(SChangelistTableRow)
```

AST · строки 122–127

```
123 Инициализирует — : _TreeItemToVisualize() , _HighlightText() , _OnPostDrop()
126 Пустое тело функции.
```

<a id="sym-1102207"></a>

## SChangelistTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 139 · prototype

```
void SChangelistTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102114)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1102208"></a>

## SChangelistTableRow::GetChangelistText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 141 · prototype

```
FText SChangelistTableRow::GetChangelistText() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102118)

<a id="sym-1102209"></a>

## SChangelistTableRow::GetChangelistDescriptionText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 142 · prototype

```
FText SChangelistTableRow::GetChangelistDescriptionText() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102119)

<a id="sym-1102210"></a>

## SChangelistTableRow::GetChangelistDescriptionSingleLineText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 143 · prototype

```
FText SChangelistTableRow::GetChangelistDescriptionSingleLineText() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102120)

<a id="sym-1102211"></a>

## SChangelistTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 145 · prototype

```
void SChangelistTableRow::PopulateSearchString(const FChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102117)

<a id="sym-1102212"></a>

## SChangelistTableRow::OnDrop

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 149 · prototype

```
FReply SChangelistTableRow::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102121)

Комментарий исходника

```
~ Begin STableRow Interface.
```

<a id="sym-1102213"></a>

## SUncontrolledChangelistTableRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 164 · function

```
SUncontrolledChangelistTableRow::SLATE_BEGIN_ARGS(SUncontrolledChangelistTableRow)
```

AST · строки 164–169

```
165 Инициализирует — : _TreeItemToVisualize() , _HighlightText() , _OnPostDrop()
168 Пустое тело функции.
```

<a id="sym-1102214"></a>

## SUncontrolledChangelistTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 181 · prototype

```
void SUncontrolledChangelistTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102128)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1102215"></a>

## SUncontrolledChangelistTableRow::GetChangelistText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 183 · prototype

```
FText SUncontrolledChangelistTableRow::GetChangelistText() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102131)

<a id="sym-1102216"></a>

## SUncontrolledChangelistTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 185 · prototype

```
void SUncontrolledChangelistTableRow::PopulateSearchString(const FUncontrolledChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102130)

<a id="sym-1102217"></a>

## SUncontrolledChangelistTableRow::OnDrop

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 189 · prototype

```
FReply SUncontrolledChangelistTableRow::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102132)

Комментарий исходника

```
~ Begin STableRow Interface.
```

<a id="sym-1102218"></a>

## SUnsavedAssetsTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 208 · prototype

```
void SUnsavedAssetsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102135)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1102219"></a>

## SFileTableRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 215 · function

```
SFileTableRow::SLATE_BEGIN_ARGS(SFileTableRow)
```

AST · строки 215–220

```
216 Инициализирует — : _TreeItemToVisualize(nullptr) , _HighlightText() , _PathFlags(SourceControlFileViewColumn::EPathFlags::Default)
219 Пустое тело функции.
```

<a id="sym-1102220"></a>

## SFileTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 233 · prototype

```
void SFileTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102137)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1102221"></a>

## SFileTableRow::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 236 · prototype

```
TSharedRef<SWidget> SFileTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102138)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-1102222"></a>

## SFileTableRow::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 238 · prototype

```
ECheckBoxState SFileTableRow::GetCheckBoxState() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102141)

<a id="sym-1102223"></a>

## SFileTableRow::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 239 · prototype

```
void SFileTableRow::SetCheckBoxState(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102142)

<a id="sym-1102224"></a>

## SFileTableRow::GetDisplayName

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 240 · prototype

```
FText SFileTableRow::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102143)

<a id="sym-1102225"></a>

## SFileTableRow::GetFilename

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 241 · prototype

```
FText SFileTableRow::GetFilename() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102144)

<a id="sym-1102226"></a>

## SFileTableRow::GetDisplayPath

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 242 · prototype

```
FText SFileTableRow::GetDisplayPath() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102145)

<a id="sym-1102227"></a>

## SFileTableRow::GetDisplayType

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 243 · prototype

```
FText SFileTableRow::GetDisplayType() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102146)

<a id="sym-1102228"></a>

## SFileTableRow::GetDisplayColor

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 244 · prototype

```
FSlateColor SFileTableRow::GetDisplayColor() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102147)

<a id="sym-1102229"></a>

## SFileTableRow::GetLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 245 · prototype

```
FText SFileTableRow::GetLastModifiedTimestamp() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102148)

<a id="sym-1102230"></a>

## SFileTableRow::GetCheckedOutByUser

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 246 · prototype

```
FText SFileTableRow::GetCheckedOutByUser() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102149)

<a id="sym-1102231"></a>

## SFileTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 248 · prototype

```
void SFileTableRow::PopulateSearchString(const FFileTreeItem & Item,SourceControlFileViewColumn::EPathFlags PathFlags,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102140)

<a id="sym-1102232"></a>

## SFileTableRow::OnDragEnter

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 252 · prototype

```
void SFileTableRow::OnDragEnter(FGeometry const & InGeometry,FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102150)

Комментарий исходника

```
~ Begin STableRow Interface.
```

<a id="sym-1102233"></a>

## SFileTableRow::OnDragLeave

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 253 · prototype

```
void SFileTableRow::OnDragLeave(FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102151)

<a id="sym-1102234"></a>

## SShelvedFilesTableRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 271 · function

```
SShelvedFilesTableRow::SLATE_BEGIN_ARGS(SShelvedFilesTableRow)
```

AST · строки 271–275

```
272 Инициализирует — : _TreeItemToVisualize() , _HighlightText()
274 Пустое тело функции.
```

<a id="sym-1102235"></a>

## SShelvedFilesTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 281 · prototype

```
void SShelvedFilesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102152)

<a id="sym-1102236"></a>

## SShelvedFilesTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 282 · prototype

```
void SShelvedFilesTableRow::PopulateSearchString(const FShelvedChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102155)

<a id="sym-1102237"></a>

## SOfflineFileTableRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 296 · function

```
SOfflineFileTableRow::SLATE_BEGIN_ARGS(SOfflineFileTableRow)
```

AST · строки 296–301

```
297 Инициализирует — : _TreeItemToVisualize() , _HighlightText() , _PathFlags(SourceControlFileViewColumn::EPathFlags::Default)
300 Пустое тело функции.
```

<a id="sym-1102238"></a>

## SOfflineFileTableRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 314 · prototype

```
void SOfflineFileTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102156)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1102239"></a>

## SOfflineFileTableRow::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 317 · prototype

```
TSharedRef<SWidget> SOfflineFileTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102157)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-1102240"></a>

## SOfflineFileTableRow::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 319 · prototype

```
ECheckBoxState SOfflineFileTableRow::GetCheckBoxState() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102163)

<a id="sym-1102241"></a>

## SOfflineFileTableRow::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 320 · prototype

```
void SOfflineFileTableRow::SetCheckBoxState(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102164)

<a id="sym-1102242"></a>

## SOfflineFileTableRow::GetDisplayName

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 321 · prototype

```
FText SOfflineFileTableRow::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102165)

<a id="sym-1102243"></a>

## SOfflineFileTableRow::GetFilename

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 322 · prototype

```
FText SOfflineFileTableRow::GetFilename() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102166)

<a id="sym-1102244"></a>

## SOfflineFileTableRow::GetDisplayPath

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 323 · prototype

```
FText SOfflineFileTableRow::GetDisplayPath() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102167)

<a id="sym-1102245"></a>

## SOfflineFileTableRow::GetDisplayType

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 324 · prototype

```
FText SOfflineFileTableRow::GetDisplayType() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102168)

<a id="sym-1102246"></a>

## SOfflineFileTableRow::GetDisplayColor

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 325 · prototype

```
FSlateColor SOfflineFileTableRow::GetDisplayColor() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102169)

<a id="sym-1102247"></a>

## SOfflineFileTableRow::GetLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 326 · prototype

```
FText SOfflineFileTableRow::GetLastModifiedTimestamp() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102170)

<a id="sym-1102248"></a>

## SOfflineFileTableRow::PopulateSearchString

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 328 · prototype

```
void SOfflineFileTableRow::PopulateSearchString(const FOfflineFileTreeItem & Item,SourceControlFileViewColumn::EPathFlags PathFlags,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102162)

<a id="sym-1102249"></a>

## SOfflineFileTableRow::OnDragEnter

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 332 · prototype

```
void SOfflineFileTableRow::OnDragEnter(FGeometry const & InGeometry,FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102171)

Комментарий исходника

```
~ Begin STableRow Interface.
```

<a id="sym-1102250"></a>

## SOfflineFileTableRow::OnDragLeave

Source/Editor/SourceControlWindows/Private/SSourceControlChangelistRows.h, строка 333 · prototype

```
void SOfflineFileTableRow::OnDragLeave(FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102172)

<a id="sym-1102251"></a>

## __anon377d403c0111::AreUnsavedAssetsPresent

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 66 · function

```
bool __anon377d403c0111::AreUnsavedAssetsPresent()
```

AST · строки 66–69

```
68 Возвращает FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum() > 0
```

<a id="sym-1102252"></a>

## __anon377d403c0111::AreControlledChangelistsEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 72 · function

```
bool __anon377d403c0111::AreControlledChangelistsEnabled()
```

AST · строки 72–75

```
74 Возвращает ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().UsesChangelists()
```

<a id="sym-1102253"></a>

## __anon377d403c0111::AreUncontrolledChangelistsEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 78 · function

```
bool __anon377d403c0111::AreUncontrolledChangelistsEnabled()
```

AST · строки 78–81

```
80 Возвращает FUncontrolledChangelistsModule::Get().IsEnabled()
```

<a id="sym-1102254"></a>

## __anon377d403c0111::AreChangelistsEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 84 · function

```
bool __anon377d403c0111::AreChangelistsEnabled()
```

AST · строки 84–87

```
86 Возвращает AreControlledChangelistsEnabled() || AreUncontrolledChangelistsEnabled()
```

<a id="sym-1102255"></a>

## __anon377d403c0111::AreWorldReloadsAllowed

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 90 · function

```
bool __anon377d403c0111::AreWorldReloadsAllowed()
```

AST · строки 90–100

```
92 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.EnableWorldReload")); ensure(CVar))
94   Возвращает CVar->GetBool()
96 Иначе
98   Возвращает false
```

<a id="sym-1102256"></a>

## __anon377d403c0111::AnyUncontrolledChangelistContainsFilename

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 102 · function

```
bool __anon377d403c0111::AnyUncontrolledChangelistContainsFilename(const FString & Filename)
```

AST · строки 102–120

```
104 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get();
106 Если (UncontrolledChangelistsModule.IsEnabled())
108   Объявляет — TArray<TSharedRef<FUncontrolledChangelistState>> UncontrolledChangelistStates = UncontrolledChangelistsModule.GetChangelistStates();
110   Перебор — for (const TSharedRef<FUncontrolledChangelistState>& UncontrolledChangelistState : UncontrolledChangelistStates)
112     Если (UncontrolledChangelistState->ContainsFilename(Filename))
114       Возвращает true
119 Возвращает false
```

<a id="sym-1102257"></a>

## __anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 130 · function

```
FText __anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded(const bool bInValidationResult,const FText & InChangelistDescription)
```

AST · строки 130–171

```
132 Объявляет — auto GetChangelistValidationTag = [] { return LOCTEXT("ValidationTag", "#changelist validated"); };
137 Объявляет — auto ContainsValidationFlag = [&GetChangelistValidationTag](const FText& InChangelistDescription) { FString DescriptionString = InChangelistDescription.ToString(); FString ValidationString = GetChangelistValidationTag().ToString(); return DescriptionString.Find(ValidationString) != INDEX_NONE; };
144 Объявляет — auto RemoveValidationFlag = [&GetChangelistValidationTag](const FText& InChangelistDescription) { FString DescriptionString = InChangelistDescription.ToString(); FString ValidationString = GetChangelistValidationTag().ToString(); DescriptionString.ReplaceInline(*ValidationString, TEXT("")); return DescriptionString; };
153 Если (bInValidationResult && USourceControlPreferences::IsValidationTagEnabled() && !ContainsValidationFlag(InChangelistDescription))
155   Объявляет — FStringOutputDevice Str;
157   Вызывает Str.SetAutoEmitLineTerminator(true)
158   Вызывает Str.Log(InChangelistDescription)
159   Вызывает Str.Log(GetChangelistValidationTag())
161   Возвращает FText::FromString(Str)
164 Если (!bInValidationResult && USourceControlPreferences::IsValidationTagEnabled() && ContainsValidationFlag(InChangelistDescription))
166   Объявляет — FString NewChangelistDescription = RemoveValidationFlag(InChangelistDescription);
167   Возвращает FText::FromString(NewChangelistDescription)
170 Возвращает InChangelistDescription
```

<a id="sym-1102258"></a>

## __anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 133 · function

```
__anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0202
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает LOCTEXT("ValidationTag", "#changelist validated")
```

<a id="sym-1102259"></a>

## __anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 138 · function

```
__anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0302(const FText& InChangelistDescription)
```

Лямбда AST · строки 138–142

```
137 Захват лямбды — [&GetChangelistValidationTag]
139 Объявляет — FString DescriptionString = InChangelistDescription.ToString();
140 Объявляет — FString ValidationString = GetChangelistValidationTag().ToString();
141 Возвращает DescriptionString.Find(ValidationString) != INDEX_NONE
```

<a id="sym-1102260"></a>

## __anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 145 · function

```
__anon377d403c0111::UpdateChangelistDescriptionToSubmitIfNeeded::__anon377d403c0402(const FText& InChangelistDescription)
```

Лямбда AST · строки 145–151

```
144 Захват лямбды — [&GetChangelistValidationTag]
146 Объявляет — FString DescriptionString = InChangelistDescription.ToString();
147 Объявляет — FString ValidationString = GetChangelistValidationTag().ToString();
148 Вызывает DescriptionString.ReplaceInline(*ValidationString, TEXT(""))
150 Возвращает DescriptionString
```

<a id="sym-1102261"></a>

## SExpandableSearchButton::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 182 · function

```
SExpandableSearchButton::SLATE_BEGIN_ARGS(SExpandableSearchButton)
```

AST · строки 182–184

```
183 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox"))
184 Пустое тело функции.
```

<a id="sym-1102262"></a>

## SExpandableSearchButton::SLATE_STYLE_ARGUMENT

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 186 · function

```
SExpandableSearchButton::SLATE_STYLE_ARGUMENT(FSearchBoxStyle,Style)
```

Границы Ctags · строки 186–214

```
194 Записывает в OnSearchBoxExpanded значение InArgs._OnSearchBoxExpanded
195 Записывает в SearchStyle значение InArgs._Style
197 Вызывает SearchBox->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SExpandableSearchButton::GetSearchBoxVisibility))
198 Записывает в SearchBoxPtr значение SearchBox
200 Операция — ChildSlot [ SNew(SCheckBox) .IsChecked(this, &SExpandableSearchButton::GetToggleButtonState) .OnCheckStateChanged(this, &SExpandableSearchButton::OnToggleButtonStateChanged) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(2.0f) .ToolTipText(NSLOCTEXT("ExpandableSearchArea", "ExpandCollapseSearchButton", "Expands or collapses the search text box")) [ SNew(SImage) .Image(&SearchStyle->GlassImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1102263"></a>

## SExpandableSearchButton::OnToggleButtonStateChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 218 · function

```
void SExpandableSearchButton::OnToggleButtonStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 218–237

```
220 Записывает в bIsExpanded значение CheckBoxState == ECheckBoxState::Checked
222 Если (TSharedPtr<SSearchBox> SearchBox = SearchBoxPtr.Pin())
224   Если (bIsExpanded)
226     Вызывает OnSearchBoxExpanded.ExecuteIfBound()
229     Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), SearchBox, EFocusCause::SetDirectly)
231   Иначе
234     Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-1102264"></a>

## SExpandableSearchButton::GetToggleButtonState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 239 · function

```
ECheckBoxState SExpandableSearchButton::GetToggleButtonState() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 239–239

```
239 Возвращает bIsExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1102265"></a>

## SExpandableSearchButton::GetSearchBoxVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 240 · function

```
EVisibility SExpandableSearchButton::GetSearchBoxVisibility() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 240–240

```
240 Возвращает bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102266"></a>

## SExpandableChangelistArea::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 253 · function

```
SExpandableChangelistArea::SLATE_BEGIN_ARGS(SExpandableChangelistArea)
```

AST · строки 253–263

```
254 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox")) , _HeaderText() , _ChangelistView() , _OnSearchBoxExpanded() , _OnNewChangelist() , _OnNewChangelistTooltip() , _NewButtonVisibility(EVisibility::Visible) , _SearchButtonVisibility(EVisibility::Visible) , _OnSearchTextChanged()
263 Пустое тело функции.
```

<a id="sym-1102267"></a>

## SExpandableChangelistArea::SLATE_STYLE_ARGUMENT

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 265 · function

```
SExpandableChangelistArea::SLATE_STYLE_ARGUMENT(FSearchBoxStyle,Style)
```

Границы Ctags · строки 265–359

```
286 Записывает в SearchBox значение SNew(SSearchBox) .OnTextChanged(InArgs._OnSearchTextChanged)
289 Операция — ChildSlot [ SAssignNew(ExpandableArea, SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 2.0f)) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._HeaderText) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(InArgs._OnNewChangelistTooltip) .OnClicked(InArgs._OnNewChangelist) .ContentPadding(FMargin(1, 0)) .Visibility(InArgs._NewButtonVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(4.0f, 0.0f) [ SNew(SExpandableSearchButton, SearchBox.ToSharedRef()) .Visibility(InArgs._SearchButtonVisibility) ] ] .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Should blend in visually with the header but technically acts like part of the body SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(FMargin(4.0f, 2.0f)) [ SearchBox.ToSharedRef() ] ] + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ InArgs._ChangelistView.ToSharedRef() ] ] ] ]
```

<a id="sym-1102268"></a>

## SExpandableChangelistArea::SetExpanded

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 361 · function

```
void SExpandableChangelistArea::SetExpanded(bool bExpanded)
```

Передаёт управление ExpandableArea->SetExpanded с аргументами bExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 361–361

```
361 Вызывает ExpandableArea->SetExpanded(bExpanded)
```

<a id="sym-1102269"></a>

## SExpandableChangelistArea::IsExpanded

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 362 · function

```
bool SExpandableChangelistArea::IsExpanded() const
```

Возвращает результат ExpandableArea->IsExpanded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает ExpandableArea->IsExpanded()
```

<a id="sym-1102270"></a>

## SExpandableChangelistArea::GetSearchedText

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 363 · function

```
FText SExpandableChangelistArea::GetSearchedText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает SearchBox->GetText()
```

<a id="sym-1102271"></a>

## SExpandableChangelistArea::GetSearchBox

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 364 · function

```
TSharedPtr<SSearchBox> SExpandableChangelistArea::GetSearchBox()
```

AST · строки 364–364

```
364 Возвращает SearchBox
```

<a id="sym-1102272"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::DoWork

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 372 · function

```
void SSourceControlChangelistsWidget::FAsyncTimestampUpdater::DoWork()
```

Границы Ctags · строки 372–385

```
374 Перебор — for (FString& Pathname : RequestedFileTimestamps)
376   Если (!bAbandon)
378     Если (FPaths::IsRelative(Pathname))
380       Записывает в Pathname значение FPaths::ConvertRelativePathToFull(Pathname)
382     Вызывает QueriedFileTimestamps.Emplace(MoveTemp(Pathname), IFileManager::Get().GetTimeStamp(*Pathname))
```

<a id="sym-1102273"></a>

## SSourceControlChangelistsWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 388 · function

```
void SSourceControlChangelistsWidget::Construct(const FArguments & InArgs)
```

AST · строки 388–618

```
390 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
393 Объявляет — ISourceControlModule& SCCModule = ISourceControlModule::Get();
394 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistModule = FUncontrolledChangelistsModule::Get();
396 Вызывает SCCModule.RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateSP(this, &SSourceControlChangelistsWidget::OnSourceControlProviderChanged))
397 Записывает в SourceControlStateChangedDelegateHandle значение SCCModule.GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SSourceControlChangelistsWidget::OnSourceControlStateChanged))
398 Вызывает UncontrolledChangelistModule.OnUncontrolledChangelistModuleChanged.AddSP(this, &SSourceControlChangelistsWidget::OnUncontrolledChangelistStateChanged)
401 Вызывает UPackage::PackageSavedWithContextEvent.AddSP(this, &SSourceControlChangelistsWidget::OnPackageSaved)
403 Вызывает IPluginManager::Get().OnPluginEdited().AddSP(this, &SSourceControlChangelistsWidget::OnPluginEdited)
406 Записывает в PrimarySortedColumn значение FName()
408 Вызывает UnsavedAssetsTreeNode.Add(MakeShared<FUnsavedAssetsTreeItem>())
410 Записывает в UnsavedAssetsTreeView значение CreateChangelistTreeView(UnsavedAssetsTreeNode)
411 Записывает в ChangelistTreeView значение CreateChangelistTreeView(ChangelistTreeNodes)
412 Записывает в UncontrolledChangelistTreeView значение CreateChangelistTreeView(UncontrolledChangelistTreeNodes)
413 Записывает в FileListView значение CreateChangelistFilesView()
414 Записывает в UnsavedAssetsFileListView значение CreateUnsavedAssetsFilesView()
416 Записывает в FileListViewSwitcher значение SNew(SWidgetSwitcher)
417 Вызывает FileListViewSwitcher->AddSlot().AttachWidget(FileListView.ToSharedRef())
418 Вызывает FileListViewSwitcher->AddSlot().AttachWidget(UnsavedAssetsFileListView.ToSharedRef())
420 Записывает в UnsavedAssetsExpandableArea значение SNew(SExpandableChangelistArea) .HeaderText_Lambda([] { return FText::Format(LOCTEXT("SourceControl_UnsavedAssets", "Unsaved Assets ({0})"), FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum()); }) .ChangelistView(UnsavedAssetsTreeView.ToSharedRef()) .NewButtonVisibility(EVisibility::Collapsed) .SearchButtonVisibility(EVisibility::Collapsed)
426 Записывает в ChangelistExpandableArea значение SNew(SExpandableChangelistArea) .HeaderText_Lambda([this]() { return FText::Format(LOCTEXT("SourceControl_ChangeLists", "Changelists ({0})"), ChangelistTreeNodes.Num()); }) .ChangelistView(ChangelistTreeView.ToSharedRef()) .OnNewChangelist_Lambda([this](){ OnNewChangelist(); return FReply::Handled(); }) .OnNewChangelistTooltip(LOCTEXT("Create_New_Changelist", "Create a new changelist.")) .SearchButtonVisibility(EVisibility::Visible) .OnSearchTextChanged(this, &SSourceControlChangelistsWidget::OnChangelistSearchTextChanged)
434 Записывает в UncontrolledChangelistExpandableArea значение SNew(SExpandableChangelistArea) .HeaderText_Lambda([this]() { return FText::Format(LOCTEXT("SourceControl_UncontrolledChangeLists", "Uncontrolled Changelists ({0})"), UncontrolledChangelistTreeNodes.Num()); }) .ChangelistView(UncontrolledChangelistTreeView.ToSharedRef()) .OnNewChangelist_Lambda([this]() { OnNewUncontrolledChangelist(); return FReply::Handled(); }) .OnNewChangelistTooltip(LOCTEXT("Create_New_Uncontrolled_Changelist", "Create a new uncontrolled changelist.")) .SearchButtonVisibility(EVisibility::Visible) // Functionality is planned but not fully implemented yet. .OnSearchTextChanged(this, &SSourceControlChangelistsWidget::OnUncontrolledChangelistSearchTextChanged)
442 Записывает в ChangelistTextFilter значение MakeShared<TTextFilter<const IChangelistTreeItem&>>(TTextFilter<const IChangelistTreeItem&>::FItemToStringArray::CreateSP(this, &SSourceControlChangelistsWidget::PopulateItemSearchStrings))
443 Вызывает ChangelistTextFilter->OnChanged().AddSP(this, &SSourceControlChangelistsWidget::OnRefreshUI, ERefreshFlags::SourceControlChangelists)
445 Записывает в UncontrolledChangelistTextFilter значение MakeShared<TTextFilter<const IChangelistTreeItem&>>(TTextFilter<const IChangelistTreeItem&>::FItemToStringArray::CreateSP(this, &SSourceControlChangelistsWidget::PopulateItemSearchStrings))
446 Вызывает UncontrolledChangelistTextFilter->OnChanged().AddSP(this, &SSourceControlChangelistsWidget::OnRefreshUI, ERefreshFlags::UncontrolledChangelists)
448 Записывает в FileTextFilter значение MakeShared<TTextFilter<const IChangelistTreeItem&>>(TTextFilter<const IChangelistTreeItem&>::FItemToStringArray::CreateSP(this, &SSourceControlChangelistsWidget::PopulateItemSearchStrings))
449 Вызывает FileTextFilter->OnChanged().AddSP(this, &SSourceControlChangelistsWidget::OnRefreshUI, ERefreshFlags::All)
451 Вызывает FUnsavedAssetsTrackerModule::Get().OnUnsavedAssetAdded.AddSP(this, &SSourceControlChangelistsWidget::OnUnsavedAssetChanged)
452 Вызывает FUnsavedAssetsTrackerModule::Get().OnUnsavedAssetRemoved.AddSP(this, &SSourceControlChangelistsWidget::OnUnsavedAssetChanged)
455 Объявляет — const float MinChangelistAreaRatio = 0.2f;
456 Объявляет — const float MaxFileAreaRation = 1.0f - MinChangelistAreaRatio;
458 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() // For the toolbar (Refresh button) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4) [ SNew(SOverlay) // To align the file search box with the Changelist/File splitter, to compute ratio on the same width. +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ MakeToolBar() ] ] +SOverlay::Slot() // That slots has the same width than the SSplitter and use the same left/right ratio to keep the search box over the file section. [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(TAttribute<float>::CreateLambda([this, MinChangelistAreaRatio]() { return FMath::Max(MinChangelistAreaRatio, ChangelistAreaSize / (ChangelistAreaSize + FileAreaSize)); })) .VAlign(VAlign_Center) [ SNew(SSpacer) // This spacer uses the same width as the Changelist area on the left. They are kept in sync. ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(TAttribute<float>::CreateLambda([this, MaxFileAreaRation]() { return FMath::Min(MaxFileAreaRation, FileAreaSize / (ChangelistAreaSize + FileAreaSize)); })) [ SAssignNew(FileSearchBox, SSearchBox) .HintText(LOCTEXT("Search_Files", "Search the files...")) .OnTextChanged(this, &SSourceControlChangelistsWidget::OnFileSearchTextChanged) ] ] ] ] +SVerticalBox::Slot() // Everything below the tools bar: changelist expandable areas + files views + status bar at the bottom [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) .ResizeMode(ESplitterResizeMode::FixedPosition) // Left slot: Changelists and uncontrolled changelists areas +SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value_Lambda([this, MinChangelistAreaRatio]() { return FMath::Max(MinChangelistAreaRatio, ChangelistAreaSize); }) .OnSlotResized_Lambda([this](float Size) { ChangelistAreaSize = Size; }) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda([] { return AreUnsavedAssetsPresent() ? EVisibility::Visible : EVisibility::Collapsed; } ) [ UnsavedAssetsExpandableArea.ToSharedRef() ] ] +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBox) .Visibility_Lambda([](){ return !AreChangelistsEnabled() ? EVisibility::Visible: EVisibility::Collapsed; }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SourceControl_Disabled", "The revision control is disabled or it doesn't support changelists.")) ] ] +SOverlay::Slot() // Visible when both Controlled and Uncontrolled changelists are enabled (Need to split vertical space) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .Visibility_Lambda([]() { return AreControlledChangelistsEnabled() && AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) // Top slot: Changelists +SSplitter::Slot() .SizeRule_Lambda([this](){ return ChangelistExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .Value(0.7) [ ChangelistExpandableArea.ToSharedRef() ] // Bottom slot: Uncontrolled Changelists +SSplitter::Slot() .SizeRule_Lambda([this](){ return UncontrolledChangelistExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .Value(0.3) [ UncontrolledChangelistExpandableArea.ToSharedRef() ] ] +SOverlay::Slot() // Visible when controlled changelists are enabled but not the uncontrolled ones. [ SNew(SBox) .Visibility_Lambda([](){ return AreControlledChangelistsEnabled() && !AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) [ ChangelistExpandableArea.ToSharedRef() ] ] +SOverlay::Slot() // Visible when uncontrolled changelist are enabled, but not the controlled ones. [ SNew(SBox) .Visibility_Lambda([](){ return !AreControlledChangelistsEnabled() && AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) [ UncontrolledChangelistExpandableArea.ToSharedRef() ] ] ] ] // Right slot: Files associated to the selected the changelist/uncontrolled changelist. +SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value_Lambda([this, MaxFileAreaRation]() { return FMath::Min(MaxFileAreaRation, FileAreaSize); }) .OnSlotResized_Lambda([this](float Size) { FileAreaSize = Size; }) [ FileListViewSwitcher.ToSharedRef() ] ] +SVerticalBox::Slot() // Status bar (Always visible if uncontrolled changelist are enabled to keep the reconcile status visible at all time) .AutoHeight() [ SNew(SBox) .Padding(0, 3) .Visibility_Lambda([this](){ return FUncontrolledChangelistsModule::Get().IsEnabled() || !RefreshStatus.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { return RefreshStatus; }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([]() { return FUncontrolledChangelistsModule::Get().GetReconcileStatus(); }) .Visibility_Lambda([]() { return AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ] ]
617 Записывает в bShouldRefresh значение true
```

<a id="sym-1102274"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 421 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0502
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — []
421 Возвращает FText::Format(LOCTEXT("SourceControl_UnsavedAssets", "Unsaved Assets ({0})"), FUnsavedAssetsTrackerModule::Get().GetUnsavedAssetNum())
```

<a id="sym-1102275"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 427 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0602()
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — [this]
427 Возвращает FText::Format(LOCTEXT("SourceControl_ChangeLists", "Changelists ({0})"), ChangelistTreeNodes.Num())
```

<a id="sym-1102276"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 429 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0702()
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — [this]
429 Вызывает OnNewChangelist()
429 Возвращает FReply::Handled()
```

<a id="sym-1102277"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 435 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0802()
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [this]
435 Возвращает FText::Format(LOCTEXT("SourceControl_UncontrolledChangeLists", "Uncontrolled Changelists ({0})"), UncontrolledChangelistTreeNodes.Num())
```

<a id="sym-1102278"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 437 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0902()
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — [this]
437 Вызывает OnNewUncontrolledChangelist()
437 Возвращает FReply::Handled()
```

<a id="sym-1102279"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 485 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0a02()
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this, MinChangelistAreaRatio]
485 Возвращает FMath::Max(MinChangelistAreaRatio, ChangelistAreaSize / (ChangelistAreaSize + FileAreaSize))
```

<a id="sym-1102280"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 493 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0b02()
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — [this, MaxFileAreaRation]
493 Возвращает FMath::Min(MaxFileAreaRation, FileAreaSize / (ChangelistAreaSize + FileAreaSize))
```

<a id="sym-1102281"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 512 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0c02()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [this, MinChangelistAreaRatio]
512 Возвращает FMath::Max(MinChangelistAreaRatio, ChangelistAreaSize)
```

<a id="sym-1102282"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 513 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0d02(float Size)
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [this]
513 Записывает в ChangelistAreaSize значение Size
```

<a id="sym-1102283"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 520 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0e02
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — []
520 Возвращает AreUnsavedAssetsPresent() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102284"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c0f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 531 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c0f02()
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — []
531 Возвращает !AreChangelistsEnabled() ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1102285"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 543 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1002()
```

Лямбда AST · строки 543–543

```
543 Захват лямбды — []
543 Возвращает AreControlledChangelistsEnabled() && AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102286"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 547 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1102()
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [this]
547 Возвращает ChangelistExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1102287"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 555 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1202()
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [this]
555 Возвращает UncontrolledChangelistExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1102288"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 564 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1302()
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — []
564 Возвращает AreControlledChangelistsEnabled() && !AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102289"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 572 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1402()
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает !AreControlledChangelistsEnabled() && AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102290"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 584 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1502()
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — [this, MaxFileAreaRation]
584 Возвращает FMath::Min(MaxFileAreaRation, FileAreaSize)
```

<a id="sym-1102291"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 585 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1602(float Size)
```

Лямбда AST · строки 585–585

```
585 Захват лямбды — [this]
585 Записывает в FileAreaSize значение Size
```

<a id="sym-1102292"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 595 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1702()
```

Лямбда AST · строки 595–595

```
595 Захват лямбды — [this]
595 Возвращает FUncontrolledChangelistsModule::Get().IsEnabled() || !RefreshStatus.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102293"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 603 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1802()
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [this]
603 Возвращает RefreshStatus
```

<a id="sym-1102294"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 610 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1902()
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — []
610 Возвращает FUncontrolledChangelistsModule::Get().GetReconcileStatus()
```

<a id="sym-1102295"></a>

## SSourceControlChangelistsWidget::Construct::__anon377d403c1a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 611 · function

```
SSourceControlChangelistsWidget::Construct::__anon377d403c1a02()
```

Лямбда AST · строки 611–611

```
611 Захват лямбды — []
611 Возвращает AreUncontrolledChangelistsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102296"></a>

## SSourceControlChangelistsWidget::~SSourceControlChangelistsWidget

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 620 · function

```
SSourceControlChangelistsWidget::~SSourceControlChangelistsWidget()
```

AST · строки 620–630

```
622 Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().StopMonitoringFiles(reinterpret_cast<uintptr_t>(this))
624 Если (TimestampUpdateTask)
626   Вызывает TimestampUpdateTask->TryAbandonTask()
627   Вызывает TimestampUpdateTask->EnsureCompletion(/*bDoWorkOnThisThreadIfNotStarted*/false)
628   Вызывает TimestampUpdateTask.Reset()
```

<a id="sym-1102297"></a>

## SSourceControlChangelistsWidget::MakeToolBar

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 632 · function

```
TSharedRef<SWidget> SSourceControlChangelistsWidget::MakeToolBar()
```

AST · строки 632–645

```
634 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
636 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this]() { RequestChangelistsRefresh(); })), NAME_None, LOCTEXT("SourceControl_RefreshButton", "Refresh"), LOCTEXT("SourceControl_RefreshButton_Tooltip", "Refreshes changelists from revision control provider."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Refresh"))
644 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-1102298"></a>

## SSourceControlChangelistsWidget::MakeToolBar::__anon377d403c1b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 638 · function

```
SSourceControlChangelistsWidget::MakeToolBar::__anon377d403c1b02()
```

Лямбда AST · строки 638–638

```
638 Захват лямбды — [this]
638 Вызывает RequestChangelistsRefresh()
```

<a id="sym-1102299"></a>

## SSourceControlChangelistsWidget::EditChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 647 · function

```
void SSourceControlChangelistsWidget::EditChangelistDescription(const FText & InNewChangelistDescription,const FSourceControlChangelistStatePtr & InChangelistState)
```

AST · строки 647–686

```
649 Если (InChangelistState->SupportsPersistentDescription())
651   Объявляет — TSharedRef<FEditChangelist> EditChangelistOperation = ISourceControlOperation::Create<FEditChangelist>();
652   Вызывает EditChangelistOperation->SetDescription(InNewChangelistDescription)
653   Вызывает Execute(LOCTEXT("Updating_Changelist_Description", "Updating changelist description..."), EditChangelistOperation, InChangelistState->GetChangelist(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Update_Changelist_Description_Succeeded", "Changelist description successfully updated."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Update_Changelist_Description_Failed", "Failed to update changelist description."), SNotificationItem::CS_Fail); } }))
666 Иначе
668   Объявляет — TArray<FString> FilesToMove;
669   Вызывает Algo::Transform(InChangelistState->GetFilesStates(), FilesToMove, [](const TSharedRef<ISourceControlState>& FileState) { return FileState->GetFilename(); })
671   Объявляет — TSharedRef<FNewChangelist> NewChangelistOperation = ISourceControlOperation::Create<FNewChangelist>();
672   Вызывает NewChangelistOperation->SetDescription(InNewChangelistDescription)
673   Вызывает Execute(LOCTEXT("Saving_Into_New_Changelist", "Saving to a new changelist..."), NewChangelistOperation, FilesToMove, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Saving_New_Changelist_Succeeded", "New changelist saved"), SNotificationItem::CS_Success); } if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Saving_New_Changelist_Failed", "Failed to save to a new changelist."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102300"></a>

## SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 655 · function

```
SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1c02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 655–664

```
654 Захват лямбды — []
656 Если (InResult == ECommandResult::Succeeded)
658   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Update_Changelist_Description_Succeeded", "Changelist description successfully updated."), SNotificationItem::CS_Success)
660 Иначе
660   Если (InResult == ECommandResult::Failed)
662     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Update_Changelist_Description_Failed", "Failed to update changelist description."), SNotificationItem::CS_Fail)
```

<a id="sym-1102301"></a>

## SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 669 · function

```
SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1d02(const TSharedRef<ISourceControlState>& FileState)
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — []
669 Возвращает FileState->GetFilename()
```

<a id="sym-1102302"></a>

## SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 675 · function

```
SSourceControlChangelistsWidget::EditChangelistDescription::__anon377d403c1e02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 675–684

```
674 Захват лямбды — []
676 Если (InResult == ECommandResult::Succeeded)
678   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Saving_New_Changelist_Succeeded", "New changelist saved"), SNotificationItem::CS_Success)
680 Если (InResult == ECommandResult::Failed)
682   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Saving_New_Changelist_Failed", "Failed to save to a new changelist."), SNotificationItem::CS_Fail)
```

<a id="sym-1102303"></a>

## SSourceControlChangelistsWidget::Tick

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 688 · function

```
void SSourceControlChangelistsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 688–851

```
690 Если (!ISourceControlModule::Get().IsEnabled() && !FUncontrolledChangelistsModule::Get().IsEnabled())
692   Завершает вызов без значения
698 Если (ISourceControlModule::Get().IsEnabled() && !bSourceControlAvailable && ISourceControlModule::Get().GetProvider().IsAvailable())
700   Записывает в bSourceControlAvailable значение true
701   Записывает в bShouldRefresh значение true
704 Объявляет — bool bSortFileView = false;
706 Если (bShouldRefresh)
708   Если (!bInitialRefreshDone)
712     Вызывает OnRefreshUI(ERefreshFlags::All)
713     Записывает в bInitialRefreshDone значение true
716   Вызывает RequestChangelistsRefresh()
717   Записывает в bShouldRefresh значение false
720 Если (bIsRefreshing)
722   Вызывает TickRefreshStatus(InDeltaTime)
725 Если (bUpdateMonitoredFileStatusList)
727   Если (FileListNodes.IsEmpty())
730     Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().StopMonitoringFiles(reinterpret_cast<uintptr_t>(this))
731     Записывает в bUpdateMonitoredFileStatusList значение false
733   Иначе
733     Если (IsFileViewSortedByFileStatusIcon())
736       Если (ChangelistTreeView->GetNumItemsSelected() > 0)
738         Вызывает RequestFileStatusRefresh(*ChangelistTreeView->GetSelectedItems()[0])
740       Иначе
740         Если (UncontrolledChangelistTreeView->GetNumItemsSelected() > 0)
742           Вызывает RequestFileStatusRefresh(*UncontrolledChangelistTreeView->GetSelectedItems()[0])
744         Иначе
744           Если (UnsavedAssetsTreeView->GetNumItemsSelected() > 0)
746             Вызывает RequestFileStatusRefresh(*UnsavedAssetsTreeView->GetSelectedItems()[0])
748       Записывает в bUpdateMonitoredFileStatusList значение false
750     Иначе
753       Объявляет — int32 ItemCount = GetActiveFileListView().GetNumGeneratedChildren();
754       Если (ItemCount > 0)
758         Объявляет — int32 ItemStart = static_cast<int32>(GetActiveFileListView().GetScrollOffset());
759         Объявляет — int32 ItemEnd = ItemStart + ItemCount;
760         Объявляет — TSet<FString> MonitoredFiles;
761         Цикл — for (int32 Index = ItemStart; Index < ItemEnd; ++Index)
763           Вызывает MonitoredFiles.Emplace(StaticCastSharedPtr<IFileViewTreeItem>(FileListNodes[Index])->GetFullPathname())
765         Вызывает RequestFileStatusRefresh(MoveTemp(MonitoredFiles))
766         Записывает в bUpdateMonitoredFileStatusList значение false
772 Объявляет — const bool bNewShowingContentVersePath = FAssetToolsModule::GetModule().Get().ShowingContentVersePath();
773 Если (bShowingContentVersePath != bNewShowingContentVersePath)
775   Записывает в bShowingContentVersePath значение bNewShowingContentVersePath
776   Записывает в bSortFileView значение true
780 Если (bShouldRefreshVersePaths && bShowingContentVersePath)
782   Записывает в bShouldRefreshVersePaths значение false
784   Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : FileListNodes)
787     Обновляет bSortFileView операцией |= с static_cast<IFileViewTreeItem*>(Item.Get())->RefreshVersePath()
792 Если (TimestampUpdateTask && TimestampUpdateTask->IsDone())
794   Объявляет — bool bUpdatedItemInView = false;
797   Если (OfflineFileItemCache.Num() > 0)
799     Цикл — for (auto It = TimestampUpdateTask->GetTask().QueriedFileTimestamps.CreateIterator(); It; ++It)
801       Если (TSharedPtr<IFileViewTreeItem>* FileViewItem = OfflineFileItemCache.Find(It->Key); FileViewItem && FileViewItem->IsValid())
803         Вызывает (*FileViewItem)->SetLastModifiedDateTime(It->Value)
804         Обновляет bUpdatedItemInView операцией |= с (*FileViewItem)->DisplayedUpdateNum == UpdateRequestNum
805         Вызывает It.RemoveCurrent()
811   Объявляет — int32 UpdateRemaining = TimestampUpdateTask->GetTask().QueriedFileTimestamps.Num();
812   Объявляет — auto UpdateCachedItems = [this, &UpdateRemaining, &bUpdatedItemInView](TMap<TSharedPtr<void>, TSharedPtr<IChangelistTreeItem>>& Cache) { for (auto It = Cache.CreateIterator(); It && UpdateRemaining > 0; ++It) { if (It->Value->GetTreeItemType() == IChangelistTreeItem::File || It->Value->GetTreeItemType() == IChangelistTreeItem::ShelvedFile) { IFileViewTreeItem* FileViewItem = static_cast<IFileViewTreeItem*>(It->Value.Get()); if (const FDateTime* Timestamp = TimestampUpdateTask->GetTask().QueriedFileTimestamps.Find(FileViewItem->GetFullPathname())) { FileViewItem->SetLastModifiedDateTime(*Timestamp); bUpdatedItemInView |= FileViewItem->DisplayedUpdateNum == UpdateRequestNum; --UpdateRemaining; } } } };
828   Вызывает UpdateCachedItems(SourceControlItemCache)
829   Вызывает UpdateCachedItems(UncontrolledChangelistItemCache)
830   Вызывает TimestampUpdateTask.Reset()
832   Если (bUpdatedItemInView && IsFileViewSortedByLastModifiedTimestamp())
834     Записывает в bSortFileView значение true
838 Если (bSortFileView)
840   Вызывает SortFileView()
841   Вызывает GetActiveFileListView().RequestListRefresh()
844 Если (!TimestampUpdateTask && OutdatedTimestampFiles.Num())
847   Записывает в TimestampUpdateTask значение MakeUnique<FAsyncTask<FAsyncTimestampUpdater>>()
848   Записывает в TimestampUpdateTask->GetTask().RequestedFileTimestamps значение MoveTemp(OutdatedTimestampFiles)
849   Вызывает TimestampUpdateTask->StartBackgroundTask()
```

<a id="sym-1102304"></a>

## SSourceControlChangelistsWidget::Tick::__anon377d403c1f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 813 · function

```
SSourceControlChangelistsWidget::Tick::__anon377d403c1f02(TMap<TSharedPtr<void>, TSharedPtr<IChangelistTreeItem>>& Cache)
```

Лямбда AST · строки 813–827

```
812 Захват лямбды — [this, &UpdateRemaining, &bUpdatedItemInView]
814 Цикл — for (auto It = Cache.CreateIterator(); It && UpdateRemaining > 0; ++It)
816   Если (It->Value->GetTreeItemType() == IChangelistTreeItem::File || It->Value->GetTreeItemType() == IChangelistTreeItem::ShelvedFile)
818     Объявляет — IFileViewTreeItem* FileViewItem = static_cast<IFileViewTreeItem*>(It->Value.Get());
819     Если (const FDateTime* Timestamp = TimestampUpdateTask->GetTask().QueriedFileTimestamps.Find(FileViewItem->GetFullPathname()))
821       Вызывает FileViewItem->SetLastModifiedDateTime(*Timestamp)
822       Обновляет bUpdatedItemInView операцией |= с FileViewItem->DisplayedUpdateNum == UpdateRequestNum
823       Операция — --UpdateRemaining
```

<a id="sym-1102305"></a>

## SSourceControlChangelistsWidget::RequestChangelistsRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 853 · function

```
void SSourceControlChangelistsWidget::RequestChangelistsRefresh()
```

AST · строки 853–885

```
855 Объявляет — bool bAnyProviderAvailable = false;
857 Если (AreControlledChangelistsEnabled())
859   Записывает в bAnyProviderAvailable значение true
860   Вызывает StartRefreshStatus()
862   Объявляет — TSharedRef<FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
863   Вызывает UpdatePendingChangelistsOperation->SetUpdateAllChangelists(true)
864   Вызывает UpdatePendingChangelistsOperation->SetUpdateFilesStates(true)
865   Вызывает UpdatePendingChangelistsOperation->SetUpdateShelvedFilesStates(true)
867   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
868   Вызывает SourceControlProvider.Execute(UpdatePendingChangelistsOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SSourceControlChangelistsWidget::OnChangelistsStatusUpdated))
869   Вызывает OnStartSourceControlOperation(UpdatePendingChangelistsOperation, LOCTEXT("SourceControl_UpdatingChangelist", "Updating changelists..."))
872 Если (AreUncontrolledChangelistsEnabled())
874   Записывает в bAnyProviderAvailable значение true
877   Вызывает FUncontrolledChangelistsModule::Get().UpdateStatus()
880 Если (!bAnyProviderAvailable)
883   Вызывает ClearChangelistsTree()
```

<a id="sym-1102306"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 887 · function

```
void SSourceControlChangelistsWidget::RequestFileStatusRefresh(const IChangelistTreeItem & Changelist)
```

AST · строки 887–911

```
889 Объявляет — TSet<FString> Pathnames;
890 Если (Changelist.GetTreeItemType() == IChangelistTreeItem::Changelist)
892   Объявляет — const FChangelistTreeItem& ChangelistItem = static_cast<const FChangelistTreeItem&>(Changelist);
893   Вызывает Algo::Transform(ChangelistItem.ChangelistState->GetFilesStates(), Pathnames, [](const TSharedRef<ISourceControlState>& FileState) { return FileState->GetFilename(); })
895 Иначе
895   Если (Changelist.GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist)
897     Объявляет — const FChangelistTreeItem& ChangelistItem = static_cast<const FChangelistTreeItem&>(*Changelist.GetParent().Get());
898     Вызывает Algo::Transform(ChangelistItem.ChangelistState->GetShelvedFilesStates(), Pathnames, [](const TSharedRef<ISourceControlState>& FileState) { return FileState->GetFilename(); })
900   Иначе
900     Если (Changelist.GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
902       Объявляет — const FUncontrolledChangelistTreeItem& ChangelistItem = static_cast<const FUncontrolledChangelistTreeItem&>(Changelist);
903       Вызывает Algo::Transform(ChangelistItem.UncontrolledChangelistState->GetFilenames(), Pathnames, [](const FString& Pathname) { return Pathname; })
906 Если (!Pathnames.IsEmpty())
909   Вызывает RequestFileStatusRefresh(MoveTemp(Pathnames))
```

<a id="sym-1102307"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 893 · function

```
SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2002(const TSharedRef<ISourceControlState>& FileState)
```

Лямбда AST · строки 893–893

```
893 Захват лямбды — []
893 Возвращает FileState->GetFilename()
```

<a id="sym-1102308"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 898 · function

```
SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2102(const TSharedRef<ISourceControlState>& FileState)
```

Лямбда AST · строки 898–898

```
898 Захват лямбды — []
898 Возвращает FileState->GetFilename()
```

<a id="sym-1102309"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 903 · function

```
SSourceControlChangelistsWidget::RequestFileStatusRefresh::__anon377d403c2202(const FString& Pathname)
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — []
903 Возвращает Pathname
```

<a id="sym-1102310"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 913 · function

```
void SSourceControlChangelistsWidget::RequestFileStatusRefresh(TSet<FString> && PathnamesToMonitor)
```

AST · строки 913–936

```
915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RequestFileStatusRefresh)
917 Если (!ISourceControlModule::Get().IsEnabled())
919   Завершает вызов без значения
926 Если (!PathnamesToMonitor.IsEmpty())
929   Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().SetMonitoringFiles(reinterpret_cast<uintptr_t>(this), MoveTemp(PathnamesToMonitor), FSourceControlFileStatusMonitor::FOnSourceControlFileStatus())
932 Иначе
934   Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().StopMonitoringFiles(reinterpret_cast<uintptr_t>(this))
```

<a id="sym-1102311"></a>

## SSourceControlChangelistsWidget::StartRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 938 · function

```
void SSourceControlChangelistsWidget::StartRefreshStatus()
```

AST · строки 938–942

```
940 Записывает в bIsRefreshing значение true
941 Записывает в RefreshStatusStartSecs значение FPlatformTime::Seconds()
```

<a id="sym-1102312"></a>

## SSourceControlChangelistsWidget::TickRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 944 · function

```
void SSourceControlChangelistsWidget::TickRefreshStatus(double InDeltaTime)
```

AST · строки 944–948

```
946 Объявляет — int32 RefreshStatusTimeElapsed = static_cast<int32>(FPlatformTime::Seconds() - RefreshStatusStartSecs);
947 Записывает в RefreshStatus значение FText::Format(LOCTEXT("SourceControl_RefreshStatus", "Refreshing changelists... ({0} s)"), FText::AsNumber(RefreshStatusTimeElapsed))
```

<a id="sym-1102313"></a>

## SSourceControlChangelistsWidget::EndRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 950 · function

```
void SSourceControlChangelistsWidget::EndRefreshStatus()
```

Выполняет присваивание bIsRefreshing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 950–953

```
952 Записывает в bIsRefreshing значение false
```

<a id="sym-1102314"></a>

## SSourceControlChangelistsWidget::ClearChangelistsTree

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 955 · function

```
void SSourceControlChangelistsWidget::ClearChangelistsTree()
```

AST · строки 955–972

```
957 Если (!ChangelistTreeNodes.IsEmpty())
959   Вызывает ChangelistTreeNodes.Reset()
960   Вызывает ChangelistTreeView->RequestTreeRefresh()
963 Если (!UncontrolledChangelistTreeNodes.IsEmpty())
965   Вызывает UncontrolledChangelistTreeNodes.Reset()
966   Вызывает UncontrolledChangelistTreeView->RequestTreeRefresh()
969 Вызывает SourceControlItemCache.Reset()
970 Вызывает UncontrolledChangelistItemCache.Reset()
971 Вызывает OfflineFileItemCache.Reset()
```

<a id="sym-1102315"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 974 · function

```
void SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets(int64 CurrUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

AST · строки 974–1057

```
976 Объявляет — const bool bBeautifyPaths = true;
977 Объявляет — const int64 PrevUpdateNum = CurrUpdateNum - 1;
978 Объявляет — int32 DisplayedItemCount = 0;
979 Объявляет — int32 VisitedItemCount = 0;
981 Объявляет — TSharedPtr<IChangelistTreeItem> UnsavedAssetsItem = UnsavedAssetsTreeView->GetNumItemsSelected() > 0 ? UnsavedAssetsTreeView->GetSelectedItems()[0] : TSharedPtr<IChangelistTreeItem>();
983 Если (!UnsavedAssetsItem)
985   Завершает вызов без значения
988 Объявляет — auto OnSourceControlCachedItemVisited = [CurrUpdateNum, &VisitedItemCount](IChangelistTreeItem* Item) { checkf(Item->VisitedUpdateNum < CurrUpdateNum, TEXT("The same revision control item was visited twice. It is likely present in more than one changelist")); Item->VisitedUpdateNum = CurrUpdateNum; ++VisitedItemCount; };
995 Объявляет — auto OnNewSourceControlItemCreated = [this, &OnSourceControlCachedItemVisited](FString Key, TSharedPtr<IFileViewTreeItem> Item) { OnSourceControlCachedItemVisited(Item.Get()); OfflineFileItemCache.Emplace(MoveTemp(Key), MoveTemp(Item)); };
1001 Объявляет — auto AddItemToFileViewWrapper = [&AddItemToFileView, &DisplayedItemCount](TSharedPtr<IFileViewTreeItem>& Item) { ++DisplayedItemCount; AddItemToFileView(Item); };
1007 Объявляет — auto RemoveDiscardedSourceControlItems = [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum]() { TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedSourceControlItems); check(OfflineFileItemCache.Num() >= VisitedItemCount); // Cannot visit items that are not cached. // Remove the items used to be visited but weren't visited during this iteration.
		int32 DiscardCount = OfflineFileItemCache.Num() - VisitedItemCount;
		for (auto It = OfflineFileItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
		{
			if (It->Value->VisitedUpdateNum < CurrUpdateNum)
			{
				It.RemoveCurrent();
				--DiscardCount;
			}
		}
		
		// Unless the FileTreeNode array was reset because the selected changelist changed, it still contains the union of items to display for this iteration and the item that were displayed last
		// iteration, so we need to remove item that aren't displayed anymore. (The FileTreeNode is not reset between updates to preserve the sort order as much as possible). if (FileListNodes.Num() > DisplayedItemCount) { // Remove items that were not displayed anymore. FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; }); } };
1033 Перебор — for (const FString& UnsavedAssetPath : FUnsavedAssetsTrackerModule::Get().GetUnsavedAssets())
1035   Объявляет — TSharedPtr<IFileViewTreeItem> FileItem;
1036   Если (TSharedPtr<IFileViewTreeItem>* CachedFileItem = OfflineFileItemCache.Find(UnsavedAssetPath); CachedFileItem && CachedFileItem->IsValid())
1038     Вызывает check((*CachedFileItem)->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
1039     Записывает в FileItem значение StaticCastSharedPtr<FOfflineFileTreeItem>(*CachedFileItem)
1040     Вызывает OnSourceControlCachedItemVisited(FileItem.Get())
1042   Иначе
1044     Записывает в FileItem значение MakeShared<FOfflineFileTreeItem>(UnsavedAssetPath)
1045     Вызывает OnNewSourceControlItemCreated(UnsavedAssetPath, FileItem)
1048   Если (FileTextFilter->PassesFilter(*FileItem))
1050     Вызывает UnsavedAssetsItem->AddChild(FileItem.ToSharedRef())
1051     Вызывает AddItemToFileViewWrapper(FileItem)
1055 Вызывает RemoveDiscardedSourceControlItems()
1056 Вызывает UnsavedAssetsTreeView->RequestTreeRefresh()
```

<a id="sym-1102316"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 989 · function

```
SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2302(IChangelistTreeItem* Item)
```

Лямбда AST · строки 989–993

```
988 Захват лямбды — [CurrUpdateNum, &VisitedItemCount]
990 Вызывает checkf(Item->VisitedUpdateNum < CurrUpdateNum, TEXT("The same revision control item was visited twice. It is likely present in more than one changelist"))
991 Записывает в Item->VisitedUpdateNum значение CurrUpdateNum
992 Операция — ++VisitedItemCount
```

<a id="sym-1102317"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 996 · function

```
SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2402(FString Key, TSharedPtr<IFileViewTreeItem> Item)
```

Лямбда AST · строки 996–999

```
995 Захват лямбды — [this, &OnSourceControlCachedItemVisited]
997 Вызывает OnSourceControlCachedItemVisited(Item.Get())
998 Вызывает OfflineFileItemCache.Emplace(MoveTemp(Key), MoveTemp(Item))
```

<a id="sym-1102318"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1002 · function

```
SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2502(TSharedPtr<IFileViewTreeItem>& Item)
```

Лямбда AST · строки 1002–1005

```
1001 Захват лямбды — [&AddItemToFileView, &DisplayedItemCount]
1003 Операция — ++DisplayedItemCount
1004 Вызывает AddItemToFileView(Item)
```

<a id="sym-1102319"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1008 · function

```
SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2602()
```

Лямбда AST · строки 1008–1031

```
1007 Захват лямбды — [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum]
1009 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedSourceControlItems)
1011 Вызывает check(OfflineFileItemCache.Num() >= VisitedItemCount)
1014 Объявляет — int32 DiscardCount = OfflineFileItemCache.Num() - VisitedItemCount;
1015 Цикл — for (auto It = OfflineFileItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
1017   Если (It->Value->VisitedUpdateNum < CurrUpdateNum)
1019     Вызывает It.RemoveCurrent()
1020     Операция — --DiscardCount
1026 Если (FileListNodes.Num() > DisplayedItemCount)
1029   Вызывает FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; })
```

<a id="sym-1102320"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2602::__anon377d403c2702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1029 · function

```
SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets::__anon377d403c2602::__anon377d403c2702(const TSharedPtr<IChangelistTreeItem>& Candidate)
```

Лямбда AST · строки 1029–1029

```
1029 Захват лямбды — [CurrUpdateNum]
1029 Возвращает Candidate->DisplayedUpdateNum < CurrUpdateNum
```

<a id="sym-1102321"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1059 · function

```
void SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets(int64 CurrUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

AST · строки 1059–1240

```
1061 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets)
1063 Объявляет — const bool bBeautifyPaths = true;
1064 Объявляет — const int64 PrevUpdateNum = CurrUpdateNum - 1;
1065 Объявляет — int32 DisplayedItemCount = 0;
1066 Объявляет — int32 VisitedItemCount = 0;
1067 Объявляет — TArray<IChangelistTreeItem*> DuplicateItems;
1069 Объявляет — TSharedPtr<IChangelistTreeItem> SelectedChangelistItem = ChangelistTreeView->GetNumItemsSelected() > 0 ? ChangelistTreeView->GetSelectedItems()[0] : TSharedPtr<IChangelistTreeItem>();
1071 Объявляет — auto HasSourceControlChangelistSelected = [&SelectedChangelistItem]() { return SelectedChangelistItem && (SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::Changelist || SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist); };
1077 Объявляет — auto OnSourceControlCachedItemVisited = [CurrUpdateNum, &VisitedItemCount, &DuplicateItems](IChangelistTreeItem* Item) { if (Item->VisitedUpdateNum < CurrUpdateNum) { Item->VisitedUpdateNum = CurrUpdateNum; ++VisitedItemCount; } else { // The same revision control item was visited twice. It is likely present in more than one changelist // This can happen in the case of a submit from outside of the editor ( e.g. from P4V ) // Handle it gracefully by ignoring the duplicate and then request a full changelists refresh for next tick DuplicateItems.Emplace(Item); } };
1093 Объявляет — auto OnNewSourceControlItemCreated = [this, &OnSourceControlCachedItemVisited](TSharedPtr<void> Key, TSharedPtr<IChangelistTreeItem> Item) { OnSourceControlCachedItemVisited(Item.Get()); SourceControlItemCache.Emplace(MoveTemp(Key), MoveTemp(Item)); };
1099 Объявляет — auto AddItemToFileViewWrapper = [&AddItemToFileView, &DisplayedItemCount](TSharedPtr<IFileViewTreeItem>& Item) { ++DisplayedItemCount; AddItemToFileView(Item); };
1105 Объявляет — auto RemoveDiscardedSourceControlItems = [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum, HasSourceControlChangelistSelected]() { TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedSourceControlItems); check(SourceControlItemCache.Num() >= VisitedItemCount); // Cannot visit items that are not cached. // Remove the items used to be visited but weren't visited during this iteration.
		int32 DiscardCount = SourceControlItemCache.Num() - VisitedItemCount;
		for (auto It = SourceControlItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
		{
			if (It->Value->VisitedUpdateNum < CurrUpdateNum)
			{
				It.RemoveCurrent();
				--DiscardCount;
			}
		}

		// If the source control feeds the file view.
		if (HasSourceControlChangelistSelected())
		{
			// Unless the FileTreeNode array was reset because the selected changelist changed, it still contains the union of items to display for this iteration and the item that were displayed last
			// iteration, so we need to remove item that aren't displayed anymore. (The FileTreeNode is not reset between updates to preserve the sort order as much as possible). if (FileListNodes.Num() > DisplayedItemCount) { // Remove items that were not displayed anymore. FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; }); } } };
1136 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1137 Объявляет — TArray<FSourceControlChangelistRef> Changelists = SourceControlProvider.GetChangelists(EStateCacheUsage::Use);
1138 Объявляет — TArray<FSourceControlChangelistStateRef> ChangelistsStates;
1139 Вызывает SourceControlProvider.GetState(Changelists, ChangelistsStates, EStateCacheUsage::Use)
1141 Вызывает ChangelistTreeNodes.Reset(ChangelistsStates.Num())
1143 Перебор — for (const TSharedRef<ISourceControlChangelistState>& ChangelistState : ChangelistsStates)
1146   Объявляет — TSharedPtr<FChangelistTreeItem> ChangelistTreeItem;
1147   Объявляет — TSharedPtr<FShelvedChangelistTreeItem> ShelvedChangelistTreeItem;
1148   Если (TSharedPtr<IChangelistTreeItem>* CachedChangelistItem = SourceControlItemCache.Find(ChangelistState); CachedChangelistItem && CachedChangelistItem->IsValid())
1150     Вызывает check((*CachedChangelistItem)->GetTreeItemType() == IChangelistTreeItem::Changelist)
1151     Записывает в ChangelistTreeItem значение StaticCastSharedPtr<FChangelistTreeItem>(*CachedChangelistItem)
1152     Вызывает ChangelistTreeItem->RemoveAllChildren()
1153     Вызывает ChangelistTreeItem->ShelvedChangelistItem->RemoveAllChildren()
1154     Вызывает OnSourceControlCachedItemVisited(ChangelistTreeItem.Get())
1156   Иначе
1158     Записывает в ChangelistTreeItem значение MakeShared<FChangelistTreeItem>(ChangelistState)
1159     Записывает в ChangelistTreeItem->ShelvedChangelistItem значение MakeShared<FShelvedChangelistTreeItem>()
1160     Вызывает OnNewSourceControlItemCreated(ChangelistState, ChangelistTreeItem)
1162   Записывает в ShelvedChangelistTreeItem значение ChangelistTreeItem->ShelvedChangelistItem
1164   Объявляет — const bool bShelvedChangelistPassesFilter = ChangelistState->GetShelvedFilesStatesNum() > 0 && ChangelistTextFilter->PassesFilter(*ShelvedChangelistTreeItem);
1165   Объявляет — const bool bShelvedChangelistMustBeDisplayed = bShelvedChangelistPassesFilter && !ChangelistTextFilter->GetRawFilterText().IsEmpty();
1166   Объявляет — const bool bChangelistPassedFilter = bShelvedChangelistMustBeDisplayed || ChangelistTextFilter->PassesFilter(*ChangelistTreeItem);
1167   Если (bChangelistPassedFilter)
1169     Вызывает ChangelistTreeNodes.Add(ChangelistTreeItem)
1170     Если (bShelvedChangelistPassesFilter)
1172       Вызывает ChangelistTreeItem->AddChild(ShelvedChangelistTreeItem.ToSharedRef())
1173       Если (bShelvedChangelistMustBeDisplayed)
1175         Вызывает ChangelistTreeView->SetItemExpansion(ChangelistTreeItem, /*bShouldExpand*/true)
1181   Объявляет — const bool bChangelistSelected = SelectedChangelistItem == ChangelistTreeItem;
1182   Перебор — for (const TSharedRef<ISourceControlState>& FileState : ChangelistState->GetFilesStates())
1184     Объявляет — TSharedPtr<IFileViewTreeItem> FileItem;
1185     Если (TSharedPtr<IChangelistTreeItem>* CachedFileItem = SourceControlItemCache.Find(FileState); CachedFileItem && CachedFileItem->IsValid())
1187       Вызывает check((*CachedFileItem)->GetTreeItemType() == IChangelistTreeItem::File)
1188       Записывает в FileItem значение StaticCastSharedPtr<FFileTreeItem>(*CachedFileItem)
1189       Вызывает OnSourceControlCachedItemVisited(FileItem.Get())
1191     Иначе
1193       Записывает в FileItem значение MakeShared<FFileTreeItem>(FileState, bBeautifyPaths)
1194       Вызывает OnNewSourceControlItemCreated(FileState, FileItem)
1197     Если (bChangelistPassedFilter && FileTextFilter->PassesFilter(*FileItem) && !DuplicateItems.Contains(FileItem.Get()))
1199       Вызывает ChangelistTreeItem->AddChild(FileItem.ToSharedRef())
1200       Если (bChangelistSelected)
1202         Вызывает AddItemToFileViewWrapper(FileItem)
1208   Объявляет — const bool bShelvedChangeslistSelected = SelectedChangelistItem == ShelvedChangelistTreeItem;
1209   Перебор — for (const TSharedRef<ISourceControlState>& ShelvedFileState : ChangelistState->GetShelvedFilesStates())
1211     Объявляет — TSharedPtr<IFileViewTreeItem> ShelvedFileItem;
1212     Если (TSharedPtr<IChangelistTreeItem>* CachedShelvedFileItem = SourceControlItemCache.Find(ShelvedFileState); CachedShelvedFileItem && CachedShelvedFileItem->IsValid())
1214       Вызывает check((*CachedShelvedFileItem)->GetTreeItemType() == IChangelistTreeItem::ShelvedFile)
1215       Записывает в ShelvedFileItem значение StaticCastSharedPtr<FShelvedFileTreeItem>(*CachedShelvedFileItem)
1216       Вызывает OnSourceControlCachedItemVisited(ShelvedFileItem.Get())
1218     Иначе
1220       Записывает в ShelvedFileItem значение MakeShared<FShelvedFileTreeItem>(ShelvedFileState, bBeautifyPaths)
1221       Вызывает OnNewSourceControlItemCreated(ShelvedFileState, ShelvedFileItem)
1224     Если (bChangelistPassedFilter && bShelvedChangelistPassesFilter && FileTextFilter->PassesFilter(*ShelvedFileItem) && !DuplicateItems.Contains(ShelvedFileItem.Get()))
1226       Вызывает ShelvedChangelistTreeItem->AddChild(ShelvedFileItem.ToSharedRef())
1227       Если (bShelvedChangeslistSelected)
1229         Вызывает AddItemToFileViewWrapper(ShelvedFileItem)
1235 Вызывает RemoveDiscardedSourceControlItems()
1236 Вызывает ChangelistTreeView->RequestTreeRefresh()
1239 Обновляет bShouldRefresh операцией |= с !DuplicateItems.IsEmpty()
```

<a id="sym-1102322"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1072 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2802()
```

Лямбда AST · строки 1072–1075

```
1071 Захват лямбды — [&SelectedChangelistItem]
1073 Возвращает SelectedChangelistItem && (SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::Changelist || SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist)
```

<a id="sym-1102323"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1078 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2902(IChangelistTreeItem* Item)
```

Лямбда AST · строки 1078–1091

```
1077 Захват лямбды — [CurrUpdateNum, &VisitedItemCount, &DuplicateItems]
1079 Если (Item->VisitedUpdateNum < CurrUpdateNum)
1081   Записывает в Item->VisitedUpdateNum значение CurrUpdateNum
1082   Операция — ++VisitedItemCount
1084 Иначе
1089   Вызывает DuplicateItems.Emplace(Item)
```

<a id="sym-1102324"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1094 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2a02(TSharedPtr<void> Key, TSharedPtr<IChangelistTreeItem> Item)
```

Лямбда AST · строки 1094–1097

```
1093 Захват лямбды — [this, &OnSourceControlCachedItemVisited]
1095 Вызывает OnSourceControlCachedItemVisited(Item.Get())
1096 Вызывает SourceControlItemCache.Emplace(MoveTemp(Key), MoveTemp(Item))
```

<a id="sym-1102325"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1100 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2b02(TSharedPtr<IFileViewTreeItem>& Item)
```

Лямбда AST · строки 1100–1103

```
1099 Захват лямбды — [&AddItemToFileView, &DisplayedItemCount]
1101 Операция — ++DisplayedItemCount
1102 Вызывает AddItemToFileView(Item)
```

<a id="sym-1102326"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1106 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2c02()
```

Лямбда AST · строки 1106–1133

```
1105 Захват лямбды — [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum, HasSourceControlChangelistSelected]
1107 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedSourceControlItems)
1109 Вызывает check(SourceControlItemCache.Num() >= VisitedItemCount)
1112 Объявляет — int32 DiscardCount = SourceControlItemCache.Num() - VisitedItemCount;
1113 Цикл — for (auto It = SourceControlItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
1115   Если (It->Value->VisitedUpdateNum < CurrUpdateNum)
1117     Вызывает It.RemoveCurrent()
1118     Операция — --DiscardCount
1123 Если (HasSourceControlChangelistSelected())
1127   Если (FileListNodes.Num() > DisplayedItemCount)
1130     Вызывает FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; })
```

<a id="sym-1102327"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2c02::__anon377d403c2d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1130 · function

```
SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets::__anon377d403c2c02::__anon377d403c2d02(const TSharedPtr<IChangelistTreeItem>& Candidate)
```

Лямбда AST · строки 1130–1130

```
1130 Захват лямбды — [CurrUpdateNum]
1130 Возвращает Candidate->DisplayedUpdateNum < CurrUpdateNum
```

<a id="sym-1102328"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1242 · function

```
void SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets(int64 CurrUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

AST · строки 1242–1416

```
1244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets)
1246 Объявляет — const bool bBeautifyPaths = true;
1247 Объявляет — const int64 PrevUpdateNum = CurrUpdateNum - 1;
1248 Объявляет — int32 DisplayedItemCount = 0;
1249 Объявляет — int32 VisitedItemCount = 0;
1250 Объявляет — TArray<IChangelistTreeItem*> DuplicateItems;
1252 Объявляет — TSharedPtr<IChangelistTreeItem> SelectedChangelistItem = UncontrolledChangelistTreeView->GetNumItemsSelected() > 0 ? UncontrolledChangelistTreeView->GetSelectedItems()[0] : TSharedPtr<IChangelistTreeItem>();
1254 Объявляет — auto HasUncontrolledChangelistSelected = [&SelectedChangelistItem]() { return SelectedChangelistItem && SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist; };
1259 Объявляет — auto OnUncontrolledChangelistCachedItemVisited = [CurrUpdateNum, &VisitedItemCount, &DuplicateItems](IChangelistTreeItem* Item) { if (Item->VisitedUpdateNum < CurrUpdateNum) { Item->VisitedUpdateNum = CurrUpdateNum; ++VisitedItemCount; } else { // The same uncontrolled item was visited twice. It is likely present in more than one uncontrolled changelist // Handle it gracefully by ignoring the duplicate and then request a full changelists refresh for next tick DuplicateItems.Emplace(Item); } };
1274 Объявляет — auto OnNewUncontrolledChangelistItemCreated = [this, &OnUncontrolledChangelistCachedItemVisited](TSharedPtr<void> Key, TSharedPtr<IChangelistTreeItem> Item) { OnUncontrolledChangelistCachedItemVisited(Item.Get()); UncontrolledChangelistItemCache.Emplace(MoveTemp(Key), MoveTemp(Item)); };
1280 Объявляет — auto OnNewOfflineFileCreated = [this, &OnUncontrolledChangelistCachedItemVisited](FString Key, TSharedPtr<IFileViewTreeItem> Item) { OnUncontrolledChangelistCachedItemVisited(Item.Get()); OfflineFileItemCache.Emplace(MoveTemp(Key), MoveTemp(Item)); };
1286 Объявляет — auto AddItemToFileViewWrapper = [&AddItemToFileView, &DisplayedItemCount](TSharedPtr<IFileViewTreeItem>& Item) { ++DisplayedItemCount; AddItemToFileView(Item); };
1292 Объявляет — auto RemoveDiscardedUncontrolledChangelistItems = [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum, HasUncontrolledChangelistSelected]() { TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedUncontrolledChangelistItems); check(UncontrolledChangelistItemCache.Num() + OfflineFileItemCache.Num() >= VisitedItemCount); // Cannot visit items that are not cached. // Remove the items used to be visited but weren't visited during this iteration.
		int32 DiscardCount = UncontrolledChangelistItemCache.Num() + OfflineFileItemCache.Num() - VisitedItemCount;
		for (auto It = UncontrolledChangelistItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
		{
			if (It->Value->VisitedUpdateNum < CurrUpdateNum)
			{
				It.RemoveCurrent();
				--DiscardCount;
			}
		}
		for (auto It = OfflineFileItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
		{
			if (It->Value->VisitedUpdateNum < CurrUpdateNum)
			{
				It.RemoveCurrent();
				--DiscardCount;
			}
		}

		// If the uncontrolled changelist feeds the file view.
		if (HasUncontrolledChangelistSelected())
		{
			// Unless the FileTreeNode array was reset because the selected changelist changed, it still contains the union of items to display for this iteration and the item that were displayed last
			// iteration, so we need to remove item that aren't displayed anymore. (The FileTreeNode is not reset between updates to preserve the sort order as much as possible). if (FileListNodes.Num() > DisplayedItemCount) { // Remove items that were not displayed anymore. FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; }); } } };
1330 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistModule = FUncontrolledChangelistsModule::Get();
1331 Объявляет — TArray<TSharedRef<FUncontrolledChangelistState>> UncontrolledChangelistStates = UncontrolledChangelistModule.GetChangelistStates();
1333 Вызывает UncontrolledChangelistTreeNodes.Reset(UncontrolledChangelistStates.Num())
1335 Перебор — for (const TSharedRef<FUncontrolledChangelistState>& UncontrolledChangelistState : UncontrolledChangelistStates)
1338   Объявляет — TSharedPtr<FUncontrolledChangelistTreeItem> UncontrolledChangelistNode;
1339   Если (TSharedPtr<IChangelistTreeItem>* CachedUncontrolledChangelistItem = UncontrolledChangelistItemCache.Find(UncontrolledChangelistState); CachedUncontrolledChangelistItem && CachedUncontrolledChangelistItem->IsValid())
1341     Вызывает check((*CachedUncontrolledChangelistItem)->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
1342     Записывает в UncontrolledChangelistNode значение StaticCastSharedPtr<FUncontrolledChangelistTreeItem>(*CachedUncontrolledChangelistItem)
1343     Вызывает UncontrolledChangelistNode->RemoveAllChildren()
1344     Вызывает OnUncontrolledChangelistCachedItemVisited(UncontrolledChangelistNode.Get())
1346   Иначе
1348     Записывает в UncontrolledChangelistNode значение MakeShared<FUncontrolledChangelistTreeItem>(UncontrolledChangelistState)
1349     Вызывает OnNewUncontrolledChangelistItemCreated(UncontrolledChangelistState, UncontrolledChangelistNode)
1352   Объявляет — const bool bChangelistPassedFilter = UncontrolledChangelistTextFilter->PassesFilter(*UncontrolledChangelistNode);
1353   Если (bChangelistPassedFilter)
1355     Вызывает UncontrolledChangelistTreeNodes.Add(UncontrolledChangelistNode)
1359   Объявляет — const bool bUncontrolledChangelistSelected = SelectedChangelistItem == UncontrolledChangelistNode;
1360   Перебор — for (const TSharedRef<ISourceControlState>& FileState : UncontrolledChangelistState->GetFilesStates())
1362     Объявляет — TSharedPtr<IFileViewTreeItem> UncontrolledFileItem;
1363     Если (TSharedPtr<IChangelistTreeItem>* CachedUncontrolledFileItem = UncontrolledChangelistItemCache.Find(FileState); CachedUncontrolledFileItem && CachedUncontrolledFileItem->IsValid())
1365       Вызывает check((*CachedUncontrolledFileItem)->GetTreeItemType() == IChangelistTreeItem::File)
1366       Записывает в UncontrolledFileItem значение StaticCastSharedPtr<FFileTreeItem>(*CachedUncontrolledFileItem)
1367       Вызывает OnUncontrolledChangelistCachedItemVisited(UncontrolledFileItem.Get())
1369     Иначе
1371       Записывает в UncontrolledFileItem значение MakeShared<FFileTreeItem>(FileState, bBeautifyPaths)
1372       Вызывает OnNewUncontrolledChangelistItemCreated(FileState, UncontrolledFileItem)
1375     Если (bChangelistPassedFilter && FileTextFilter->PassesFilter(*UncontrolledFileItem) && !DuplicateItems.Contains(UncontrolledFileItem.Get()))
1377       Вызывает UncontrolledChangelistNode->AddChild(UncontrolledFileItem.ToSharedRef())
1378       Если (bUncontrolledChangelistSelected)
1380         Вызывает AddItemToFileViewWrapper(UncontrolledFileItem)
1386   Перебор — for (const FString& Filename : UncontrolledChangelistState->GetOfflineFiles())
1388     Объявляет — TSharedPtr<IFileViewTreeItem> OfflineFileItem;
1389     Если (TSharedPtr<IFileViewTreeItem>* CachedOfflineFileItem = OfflineFileItemCache.Find(Filename))
1391       Записывает в OfflineFileItem значение *CachedOfflineFileItem
1392       Вызывает OnUncontrolledChangelistCachedItemVisited(OfflineFileItem.Get())
1394     Иначе
1396       Записывает в OfflineFileItem значение MakeShared<FOfflineFileTreeItem>(Filename)
1397       Вызывает OnNewOfflineFileCreated(Filename, OfflineFileItem)
1400     Если (bChangelistPassedFilter && FileTextFilter->PassesFilter(*OfflineFileItem) && !DuplicateItems.Contains(OfflineFileItem.Get()))
1402       Вызывает UncontrolledChangelistNode->AddChild(OfflineFileItem.ToSharedRef())
1403       Если (bUncontrolledChangelistSelected)
1405         Вызывает AddItemToFileViewWrapper(OfflineFileItem)
1411 Вызывает RemoveDiscardedUncontrolledChangelistItems()
1412 Вызывает UncontrolledChangelistTreeView->RequestTreeRefresh()
1415 Обновляет bShouldRefresh операцией |= с !DuplicateItems.IsEmpty()
```

<a id="sym-1102329"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c2e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1255 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c2e02()
```

Лямбда AST · строки 1255–1257

```
1254 Захват лямбды — [&SelectedChangelistItem]
1256 Возвращает SelectedChangelistItem && SelectedChangelistItem->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist
```

<a id="sym-1102330"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c2f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1260 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c2f02(IChangelistTreeItem* Item)
```

Лямбда AST · строки 1260–1272

```
1259 Захват лямбды — [CurrUpdateNum, &VisitedItemCount, &DuplicateItems]
1261 Если (Item->VisitedUpdateNum < CurrUpdateNum)
1263   Записывает в Item->VisitedUpdateNum значение CurrUpdateNum
1264   Операция — ++VisitedItemCount
1266 Иначе
1270   Вызывает DuplicateItems.Emplace(Item)
```

<a id="sym-1102331"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1275 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3002(TSharedPtr<void> Key, TSharedPtr<IChangelistTreeItem> Item)
```

Лямбда AST · строки 1275–1278

```
1274 Захват лямбды — [this, &OnUncontrolledChangelistCachedItemVisited]
1276 Вызывает OnUncontrolledChangelistCachedItemVisited(Item.Get())
1277 Вызывает UncontrolledChangelistItemCache.Emplace(MoveTemp(Key), MoveTemp(Item))
```

<a id="sym-1102332"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1281 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3102(FString Key, TSharedPtr<IFileViewTreeItem> Item)
```

Лямбда AST · строки 1281–1284

```
1280 Захват лямбды — [this, &OnUncontrolledChangelistCachedItemVisited]
1282 Вызывает OnUncontrolledChangelistCachedItemVisited(Item.Get())
1283 Вызывает OfflineFileItemCache.Emplace(MoveTemp(Key), MoveTemp(Item))
```

<a id="sym-1102333"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1287 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3202(TSharedPtr<IFileViewTreeItem>& Item)
```

Лямбда AST · строки 1287–1290

```
1286 Захват лямбды — [&AddItemToFileView, &DisplayedItemCount]
1288 Операция — ++DisplayedItemCount
1289 Вызывает AddItemToFileView(Item)
```

<a id="sym-1102334"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1293 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3302()
```

Лямбда AST · строки 1293–1328

```
1292 Захват лямбды — [this, VisitedItemCount, DisplayedItemCount, CurrUpdateNum, HasUncontrolledChangelistSelected]
1294 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::RemoveDiscardedUncontrolledChangelistItems)
1296 Вызывает check(UncontrolledChangelistItemCache.Num() + OfflineFileItemCache.Num() >= VisitedItemCount)
1299 Объявляет — int32 DiscardCount = UncontrolledChangelistItemCache.Num() + OfflineFileItemCache.Num() - VisitedItemCount;
1300 Цикл — for (auto It = UncontrolledChangelistItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
1302   Если (It->Value->VisitedUpdateNum < CurrUpdateNum)
1304     Вызывает It.RemoveCurrent()
1305     Операция — --DiscardCount
1308 Цикл — for (auto It = OfflineFileItemCache.CreateIterator(); It && DiscardCount > 0 ; ++It)
1310   Если (It->Value->VisitedUpdateNum < CurrUpdateNum)
1312     Вызывает It.RemoveCurrent()
1313     Операция — --DiscardCount
1318 Если (HasUncontrolledChangelistSelected())
1322   Если (FileListNodes.Num() > DisplayedItemCount)
1325     Вызывает FileListNodes.RemoveAll([CurrUpdateNum](const TSharedPtr<IChangelistTreeItem>& Candidate) { return Candidate->DisplayedUpdateNum < CurrUpdateNum; })
```

<a id="sym-1102335"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3302::__anon377d403c3402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1325 · function

```
SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets::__anon377d403c3302::__anon377d403c3402(const TSharedPtr<IChangelistTreeItem>& Candidate)
```

Лямбда AST · строки 1325–1325

```
1325 Захват лямбды — [CurrUpdateNum]
1325 Возвращает Candidate->DisplayedUpdateNum < CurrUpdateNum
```

<a id="sym-1102336"></a>

## SSourceControlChangelistsWidget::OnRefreshUI

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1418 · function

```
void SSourceControlChangelistsWidget::OnRefreshUI(ERefreshFlags RefreshFlag)
```

AST с фрагментами · строки 1418–1517

```
1420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::OnRefreshUI)
1434 Если (!AreChangelistsEnabled())
1436   Вызывает ClearChangelistsTree()
1437   Завершает вызов без значения
1440 Объявляет — const int64 PrevUpdateNum = UpdateRequestNum;
1441 Объявляет — const int64 CurrUpdateNum = ++UpdateRequestNum;
1442 Объявляет — int32 NewDisplayedItemCount = 0;
1443 Объявляет — bool bDisplayedIconsPriorityChanged = false;
1445 Объявляет — auto AddItemToFileView = [this, &NewDisplayedItemCount, &bDisplayedIconsPriorityChanged, PrevUpdateNum, CurrUpdateNum](TSharedPtr<IFileViewTreeItem>& Item) { // If the items wasn't displayed last update.
		// Or, if FileListNodes was cleared from OnChangelistSelectionChanged
		if (Item->DisplayedUpdateNum != PrevUpdateNum || !FileListNodes.Contains(Item))
		{
			checkfSlow(!FileListNodes.Contains(Item), TEXT("Inserting duplicated items. Something is wrong with the display update number."))

			++NewDisplayedItemCount;
			bUpdateMonitoredFileStatusList = true;

			// Add item at the end, will need to sort the list if the view is sorted.
			FileListNodes.Emplace(Item);

			// That's the first time the item is displayed. if (Item->DisplayedUpdateNum == -1) { Item->SetLastModifiedDateTime(IFileManager::Get().GetTimeStamp(*Item->GetFullPathname())); } } // Check when the file status changes (possibly invalidating sorting) int32 IconSortingPriority = Item->GetIconSortingPriority(); if (Item->DisplayedIconPriority != IconSortingPriority) { bDisplayedIconsPriorityChanged = true; Item->DisplayedIconPriority = IconSortingPriority; } // Mark this item as 'displayed' at this 'iteration'. Item->DisplayedUpdateNum = CurrUpdateNum; };
1478 Объявляет — bool bFileViewUpdated = false;
1479 Если (EnumHasAnyFlags(RefreshFlag, ERefreshFlags::SourceControlChangelists))
1481   Вызывает OnRefreshSourceControlWidgets(CurrUpdateNum, AddItemToFileView)
1482   Обновляет bFileViewUpdated операцией |= с (ChangelistTreeView->GetNumItemsSelected() > 0)
1484 Если (EnumHasAnyFlags(RefreshFlag, ERefreshFlags::UncontrolledChangelists))
1486   Вызывает OnRefreshUncontrolledChangelistWidgets(CurrUpdateNum, AddItemToFileView)
1487   Обновляет bFileViewUpdated операцией |= с (UncontrolledChangelistTreeView->GetNumItemsSelected() > 0)
1489 Если (EnumHasAnyFlags(RefreshFlag, ERefreshFlags::UnsavedAssets))
1491   Вызывает OnRefreshUnsavedAssetsWidgets(CurrUpdateNum, AddItemToFileView)
1492   Обновляет bFileViewUpdated операцией |= с (UnsavedAssetsTreeView->GetNumItemsSelected() > 0)
1495 Если (!bFileViewUpdated)
1498   Перебор — for (TSharedPtr<IChangelistTreeItem>& Item : FileListNodes)
1500     Записывает в Item->DisplayedUpdateNum значение CurrUpdateNum
1504 Если (FilesToSelect.Num() > 0)
1506   Объявляет — TArray<FString> LocalFilesToSelect(MoveTemp(FilesToSelect));
1507   Вызывает SetSelectedFiles(LocalFilesToSelect)
1510 Объявляет — const bool bNeedSorting = !PrimarySortedColumn.IsNone() && (NewDisplayedItemCount > 0 || (IsFileViewSortedByFileStatusIcon() && bDisplayedIconsPriorityChanged));
1511 Если (bNeedSorting)
1513   Вызывает SortFileView()
1516 Вызывает GetActiveFileListView().RequestListRefresh()
```

<a id="sym-1102337"></a>

## SSourceControlChangelistsWidget::OnRefreshUI::__anon377d403c3502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1446 · function

```
SSourceControlChangelistsWidget::OnRefreshUI::__anon377d403c3502(TSharedPtr<IFileViewTreeItem>& Item)
```

Лямбда AST с фрагментами · строки 1446–1476

```
1445 Захват лямбды — [this, &NewDisplayedItemCount, &bDisplayedIconsPriorityChanged, PrevUpdateNum, CurrUpdateNum]
1449 Если (Item->DisplayedUpdateNum != PrevUpdateNum || !FileListNodes.Contains(Item))
1451   Операция — checkfSlow(!FileListNodes.Contains(Item), TEXT("Inserting duplicated items. Something is wrong with the display update number.")) ++
1453   Операция — NewDisplayedItemCount
1454   Записывает в bUpdateMonitoredFileStatusList значение true
1457   Вызывает FileListNodes.Emplace(Item)
1460   Если (Item->DisplayedUpdateNum == -1)
1462     Вызывает Item->SetLastModifiedDateTime(IFileManager::Get().GetTimeStamp(*Item->GetFullPathname()))
1467 Объявляет — int32 IconSortingPriority = Item->GetIconSortingPriority();
1468 Если (Item->DisplayedIconPriority != IconSortingPriority)
1470   Записывает в bDisplayedIconsPriorityChanged значение true
1471   Записывает в Item->DisplayedIconPriority значение IconSortingPriority
1475 Записывает в Item->DisplayedUpdateNum значение CurrUpdateNum
```

<a id="sym-1102338"></a>

## SSourceControlChangelistsWidget::OnSourceControlProviderChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1519 · function

```
void SSourceControlChangelistsWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 1519–1538

```
1521 Вызывает OldProvider.UnregisterSourceControlStateChanged_Handle(SourceControlStateChangedDelegateHandle)
1522 Записывает в SourceControlStateChangedDelegateHandle значение NewProvider.RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SSourceControlChangelistsWidget::OnSourceControlStateChanged))
1524 Записывает в bSourceControlAvailable значение NewProvider.IsAvailable()
1525 Записывает в bShouldRefresh значение true
1527 Если (&NewProvider != &OldProvider)
1529   Если (ChangelistTreeView->GetNumItemsSelected() > 0)
1531     Вызывает FileListNodes.Reset()
1532     Вызывает GetActiveFileListView().RequestListRefresh()
1534   Вызывает ChangelistTreeNodes.Reset()
1535   Вызывает SourceControlItemCache.Reset()
1536   Вызывает ChangelistTreeView->RequestTreeRefresh()
```

<a id="sym-1102339"></a>

## SSourceControlChangelistsWidget::OnSourceControlStateChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1540 · function

```
void SSourceControlChangelistsWidget::OnSourceControlStateChanged()
```

AST · строки 1540–1547

```
1542 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::OnSourceControlStateChanged)
1546 Вызывает OnRefreshUI(ERefreshFlags::SourceControlChangelists)
```

<a id="sym-1102340"></a>

## SSourceControlChangelistsWidget::OnChangelistsStatusUpdated

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1549 · function

```
void SSourceControlChangelistsWidget::OnChangelistsStatusUpdated(const TSharedRef<ISourceControlOperation> & InOperation,ECommandResult::Type InType)
```

AST · строки 1549–1554

```
1552 Вызывает OnEndSourceControlOperation(InOperation, InType)
1553 Вызывает EndRefreshStatus()
```

<a id="sym-1102341"></a>

## SSourceControlChangelistsWidget::OnUncontrolledChangelistStateChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1556 · function

```
void SSourceControlChangelistsWidget::OnUncontrolledChangelistStateChanged()
```

Передаёт управление OnRefreshUI с аргументами ERefreshFlags::UncontrolledChangelists. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1558 Вызывает OnRefreshUI(ERefreshFlags::UncontrolledChangelists)
```

<a id="sym-1102342"></a>

## SSourceControlChangelistsWidget::GetCurrentChangelistState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1561 · function

```
FSourceControlChangelistStatePtr SSourceControlChangelistsWidget::GetCurrentChangelistState() const
```

AST · строки 1561–1575

```
1563 Если (!ChangelistTreeView)
1565   Возвращает nullptr
1568 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedItems = ChangelistTreeView->GetSelectedItems();
1569 Если (SelectedItems.Num() != 1 || SelectedItems[0]->GetTreeItemType() != IChangelistTreeItem::Changelist)
1571   Возвращает nullptr
1574 Возвращает StaticCastSharedPtr<FChangelistTreeItem>(SelectedItems[0])->ChangelistState
```

<a id="sym-1102343"></a>

## SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelistState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1577 · function

```
FUncontrolledChangelistStatePtr SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelistState() const
```

AST · строки 1577–1591

```
1579 Если (!UncontrolledChangelistTreeView)
1581   Возвращает nullptr
1584 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedItems = UncontrolledChangelistTreeView->GetSelectedItems();
1585 Если (SelectedItems.Num() != 1 || SelectedItems[0]->GetTreeItemType() != IChangelistTreeItem::UncontrolledChangelist)
1587   Возвращает nullptr
1590 Возвращает StaticCastSharedPtr<FUncontrolledChangelistTreeItem>(SelectedItems[0])->UncontrolledChangelistState
```

<a id="sym-1102344"></a>

## SSourceControlChangelistsWidget::GetCurrentChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1593 · function

```
FSourceControlChangelistPtr SSourceControlChangelistsWidget::GetCurrentChangelist()
```

AST · строки 1593–1597

```
1595 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetCurrentChangelistState();
1596 Возвращает ChangelistState ? (FSourceControlChangelistPtr)(ChangelistState->GetChangelist()) : nullptr
```

<a id="sym-1102345"></a>

## SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1599 · function

```
TOptional<FUncontrolledChangelist> SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelist() const
```

AST · строки 1599–1603

```
1601 Объявляет — FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetCurrentUncontrolledChangelistState();
1602 Возвращает UncontrolledChangelistState ? UncontrolledChangelistState->Changelist : TOptional<FUncontrolledChangelist>()
```

<a id="sym-1102346"></a>

## SSourceControlChangelistsWidget::GetChangelistStateFromSelection

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1605 · function

```
FSourceControlChangelistStatePtr SSourceControlChangelistsWidget::GetChangelistStateFromSelection()
```

AST · строки 1605–1624

```
1607 Объявляет — TArray<FChangelistTreeItemPtr> SelectedItems = ChangelistTreeView->GetSelectedItems();
1608 Если (SelectedItems.Num() == 0)
1610   Возвращает nullptr
1613 Объявляет — FChangelistTreeItemPtr Item = SelectedItems[0];
1614 Цикл с условием — while (Item)
1616   Если (Item->GetTreeItemType() == IChangelistTreeItem::Changelist)
1618     Возвращает StaticCastSharedPtr<FChangelistTreeItem>(Item)->ChangelistState
1620   Записывает в Item значение Item->GetParent()
1623 Возвращает nullptr
```

<a id="sym-1102347"></a>

## SSourceControlChangelistsWidget::GetChangelistFromSelection

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1626 · function

```
FSourceControlChangelistPtr SSourceControlChangelistsWidget::GetChangelistFromSelection()
```

AST · строки 1626–1630

```
1628 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetChangelistStateFromSelection();
1629 Возвращает ChangelistState ? (FSourceControlChangelistPtr)(ChangelistState->GetChangelist()) : nullptr
```

<a id="sym-1102348"></a>

## SSourceControlChangelistsWidget::SetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1632 · function

```
void SSourceControlChangelistsWidget::SetSelectedFiles(const TArray<FString> & Filenames)
```

AST · строки 1632–1738

```
1634 Если (bShouldRefresh || bIsRefreshing)
1636   Записывает в FilesToSelect значение Filenames
1637   Завершает вызов без значения
1640 Вызывает check(Filenames.Num() > 0)
1643 Объявляет — auto FindChangelist = [this](const FString& Filename) -> TSharedPtr<IChangelistTreeItem> { for (const TSharedPtr<IChangelistTreeItem>& Item : ChangelistTreeNodes) { for (const TSharedPtr<IChangelistTreeItem>& ChildItem : Item->GetChildren()) { if (ChildItem->GetTreeItemType() == IChangelistTreeItem::File) { const FString& ChildFilename = StaticCastSharedPtr<FFileTreeItem>(ChildItem)->GetFullPathname(); if (ChildFilename.Compare(Filename, ESearchCase::IgnoreCase) == 0) { return Item; } } } } for (const TSharedPtr<IChangelistTreeItem>& Item : UncontrolledChangelistTreeNodes) { for (const TSharedPtr<IChangelistTreeItem>& ChildItem : Item->GetChildren()) { if (ChildItem->GetTreeItemType() == IChangelistTreeItem::File || ChildItem->GetTreeItemType() == IChangelistTreeItem::OfflineFile) { const FString& ChildFilename = StaticCastSharedPtr<IFileViewTreeItem>(ChildItem)->GetFullPathname(); if (ChildFilename.Compare(Filename, ESearchCase::IgnoreCase) == 0) { return Item; } } } } return nullptr; };
1678 Объявляет — TSharedPtr<IChangelistTreeItem> FoundChangelistTreeItem = nullptr;
1680 Цикл — for (int32 Index = Filenames.Num() - 1; Index >= 0; --Index)
1682   Если (TSharedPtr<IChangelistTreeItem> ChangelistTreeItem = FindChangelist(Filenames[Index]))
1684     Записывает в FoundChangelistTreeItem значение ChangelistTreeItem
1685     Выходит из ближайшего цикла или switch — break;
1690 Вызывает GetActiveFileListView().ClearSelection()
1691 Объявляет — TSharedPtr<IChangelistTreeItem> LastFoundItem;
1694 Если (FoundChangelistTreeItem)
1697   Объявляет — TSet<FString> FilenamesLowerCase;
1698   Вызывает Algo::Transform(Filenames, FilenamesLowerCase, [](const FString& Filename) { return Filename.ToLower(); })
1700   Перебор — for (const TSharedPtr<IChangelistTreeItem>& ChildItem : FoundChangelistTreeItem->GetChildren())
1702     Если (ChildItem->GetTreeItemType() == IChangelistTreeItem::File || ChildItem->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
1704       Объявляет — const FString ChildFilename = StaticCastSharedPtr<IFileViewTreeItem>(ChildItem)->GetFullPathname().ToLower();
1705       Если (FilenamesLowerCase.Contains(ChildFilename))
1707         Вызывает GetActiveFileListView().SetItemSelection(ChildItem, /*bSelected*/true)
1708         Записывает в LastFoundItem значение ChildItem
1713   Если (LastFoundItem)
1715     Если (FoundChangelistTreeItem->GetTreeItemType() == IChangelistTreeItem::Changelist)
1718       Вызывает ChangelistExpandableArea->SetExpanded(true)
1720       Если (ChangelistTreeView->GetNumItemsSelected() == 0 || ChangelistTreeView->GetSelectedItems()[0] != FoundChangelistTreeItem)
1722         Вызывает ChangelistTreeView->SetSelection(FoundChangelistTreeItem)
1725     Иначе
1725       Если (FoundChangelistTreeItem->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
1728         Вызывает UncontrolledChangelistExpandableArea->SetExpanded(true)
1730         Если (UncontrolledChangelistTreeView->GetNumItemsSelected() == 0 || UncontrolledChangelistTreeView->GetSelectedItems()[0] != FoundChangelistTreeItem)
1732           Вызывает UncontrolledChangelistTreeView->SetSelection(FoundChangelistTreeItem)
1735     Вызывает GetActiveFileListView().RequestScrollIntoView(LastFoundItem)
```

<a id="sym-1102349"></a>

## SSourceControlChangelistsWidget::SetSelectedFiles::__anon377d403c3602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1644 · function

```
TSharedPtr<IChangelistTreeItem> SSourceControlChangelistsWidget::SetSelectedFiles::__anon377d403c3602(const FString& Filename)
```

Лямбда AST · строки 1644–1676

```
1643 Захват лямбды — [this]
1645 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : ChangelistTreeNodes)
1647   Перебор — for (const TSharedPtr<IChangelistTreeItem>& ChildItem : Item->GetChildren())
1649     Если (ChildItem->GetTreeItemType() == IChangelistTreeItem::File)
1651       Объявляет — const FString& ChildFilename = StaticCastSharedPtr<FFileTreeItem>(ChildItem)->GetFullPathname();
1652       Если (ChildFilename.Compare(Filename, ESearchCase::IgnoreCase) == 0)
1654         Возвращает Item
1660 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : UncontrolledChangelistTreeNodes)
1662   Перебор — for (const TSharedPtr<IChangelistTreeItem>& ChildItem : Item->GetChildren())
1664     Если (ChildItem->GetTreeItemType() == IChangelistTreeItem::File || ChildItem->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
1666       Объявляет — const FString& ChildFilename = StaticCastSharedPtr<IFileViewTreeItem>(ChildItem)->GetFullPathname();
1667       Если (ChildFilename.Compare(Filename, ESearchCase::IgnoreCase) == 0)
1669         Возвращает Item
1675 Возвращает nullptr
```

<a id="sym-1102350"></a>

## SSourceControlChangelistsWidget::SetSelectedFiles::__anon377d403c3702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1698 · function

```
SSourceControlChangelistsWidget::SetSelectedFiles::__anon377d403c3702(const FString& Filename)
```

Лямбда AST · строки 1698–1698

```
1698 Захват лямбды — []
1698 Возвращает Filename.ToLower()
```

<a id="sym-1102351"></a>

## SSourceControlChangelistsWidget::HasFilesSelected

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1740 · function

```
bool SSourceControlChangelistsWidget::HasFilesSelected() const
```

AST · строки 1740–1770

```
1742 Если (GetActiveFileListView().GetNumItemsSelected() == 0)
1744   Возвращает false
1746 Если (ChangelistTreeView->GetNumItemsSelected() > 0)
1748   Выбор ветви — switch (ChangelistTreeView->GetSelectedItems()[0]->GetTreeItemType())
1750     Ветка IChangelistTreeItem::Changelist
1751       Возвращает true
1752     Ветка IChangelistTreeItem::UncontrolledChangelist
1753       Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : FileListView->GetSelectedItems())
1755         Если (Item->GetTreeItemType() == IChangelistTreeItem::File)
1757           Возвращает true
1760     Ветка default
1761       Выходит из ближайшего цикла или switch — break;
1764 Если (UnsavedAssetsFileListView->GetSelectedItems().Num() > 0)
1766   Возвращает true
1769 Возвращает false
```

<a id="sym-1102352"></a>

## SSourceControlChangelistsWidget::GetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1772 · function

```
TArray<FString> SSourceControlChangelistsWidget::GetSelectedFiles()
```

AST · строки 1772–1784

```
1774 Объявляет — TArray<FString> Files;
1775 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : FileListView->GetSelectedItems())
1777   Если (Item->GetTreeItemType() == IChangelistTreeItem::File)
1779     Вызывает Files.Add(StaticCastSharedPtr<FFileTreeItem>(Item)->FileState->GetFilename())
1783 Возвращает Files
```

<a id="sym-1102353"></a>

## SSourceControlChangelistsWidget::GetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1786 · function

```
void SSourceControlChangelistsWidget::GetSelectedFiles(TArray<FString> & OutControlledFiles,TArray<FString> & OutUncontrolledFiles)
```

AST · строки 1786–1831

```
1788 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : GetActiveFileListView().GetSelectedItems())
1790   Если (Item->GetTreeItemType() == IChangelistTreeItem::File)
1792     Если (TSharedPtr<IChangelistTreeItem> Parent = Item->GetParent())
1794       Объявляет — const FString& Filename = StaticCastSharedPtr<FFileTreeItem>(Item)->FileState->GetFilename();
1796       Если (Parent->GetTreeItemType() == IChangelistTreeItem::Changelist)
1798         Вызывает OutControlledFiles.Add(Filename)
1800       Иначе
1800         Если (Parent->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
1802           Вызывает OutUncontrolledFiles.Add(Filename)
1806   Иначе
1806     Если (Item->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
1808       Если (TSharedPtr<IChangelistTreeItem> Parent = Item->GetParent())
1810         Если (Parent->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
1812           Объявляет — const FString& Filename = StaticCastSharedPtr<FOfflineFileTreeItem>(Item)->GetFullPathname();
1813           Вызывает OutUncontrolledFiles.Add(Filename)
1815         Иначе
1815           Если (Parent->GetTreeItemType() == IChangelistTreeItem::UnsavedAssets)
1817             Объявляет — const FString& Filename = StaticCastSharedPtr<FOfflineFileTreeItem>(Item)->GetFullPathname();
1819             Если (AnyUncontrolledChangelistContainsFilename(Filename))
1821               Вызывает OutUncontrolledFiles.Add(Filename)
1823             Иначе
1825               Вызывает OutControlledFiles.Add(Filename)
```

<a id="sym-1102354"></a>

## SSourceControlChangelistsWidget::GetSelectedFileStates

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1833 · function

```
void SSourceControlChangelistsWidget::GetSelectedFileStates(TArray<FSourceControlStateRef> & OutControlledFileStates,TArray<FSourceControlStateRef> & OutUncontrolledFileStates)
```

AST · строки 1833–1856

```
1835 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedItems = GetActiveFileListView().GetSelectedItems();
1837 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : SelectedItems)
1839   Если (Item->GetTreeItemType() != IChangelistTreeItem::File)
1841     Переходит к следующей итерации — continue;
1844   Если (const TSharedPtr<IChangelistTreeItem>& Parent = Item->GetParent())
1846     Если (Parent->GetTreeItemType() == IChangelistTreeItem::Changelist)
1848       Вызывает OutControlledFileStates.Add(StaticCastSharedPtr<FFileTreeItem>(Item)->FileState)
1850     Иначе
1850       Если (Parent->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
1852         Вызывает OutUncontrolledFileStates.Add(StaticCastSharedPtr<FFileTreeItem>(Item)->FileState)
```

<a id="sym-1102355"></a>

## SSourceControlChangelistsWidget::HasShelvedFilesSelected

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1858 · function

```
bool SSourceControlChangelistsWidget::HasShelvedFilesSelected() const
```

AST · строки 1858–1863

```
1860 Возвращает FileListView->GetNumItemsSelected() > 0 && ChangelistTreeView->GetNumItemsSelected() > 0 && ChangelistTreeView->GetSelectedItems()[0]->GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist
```

<a id="sym-1102356"></a>

## SSourceControlChangelistsWidget::GetSelectedShelvedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1865 · function

```
TArray<FString> SSourceControlChangelistsWidget::GetSelectedShelvedFiles()
```

AST · строки 1865–1900

```
1867 Объявляет — TArray<FString> ShelvedFiles;
1869 Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : FileListView->GetSelectedItems())
1871   Если (Item->GetTreeItemType() == IChangelistTreeItem::ShelvedFile)
1873     Вызывает ShelvedFiles.Add(StaticCastSharedPtr<FShelvedFileTreeItem>(Item)->FileState->GetFilename())
1878 Если (ShelvedFiles.IsEmpty())
1881   Перебор — for (const TSharedPtr<IChangelistTreeItem>& Item : ChangelistTreeView->GetSelectedItems())
1883     Если (Item->GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist)
1886       Перебор — for (const TSharedPtr<IChangelistTreeItem>& Children : Item->GetChildren())
1888         Если (Children->GetTreeItemType() == IChangelistTreeItem::ShelvedFile)
1890           Вызывает ShelvedFiles.Add(StaticCastSharedPtr<FShelvedFileTreeItem>(Children)->FileState->GetFilename())
1894       Выходит из ближайшего цикла или switch — break;
1899 Возвращает ShelvedFiles
```

<a id="sym-1102357"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1902 · function

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 1902–1905

```
1904 Возвращает Execute(Message, InOperation, nullptr, TArray<FString>(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-1102358"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1907 · function

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,TSharedPtr<ISourceControlChangelist> InChangelist,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 1907–1910

```
1909 Возвращает Execute(Message, InOperation, MoveTemp(InChangelist), TArray<FString>(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-1102359"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1912 · function

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

Возвращает результат Execute с аргументами Message, InOperation, nullptr, InFiles, InConcurrency, InOperationCompleteDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1912–1915

```
1914 Возвращает Execute(Message, InOperation, nullptr, InFiles, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-1102360"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1917 · function

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,TSharedPtr<ISourceControlChangelist> InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 1917–1947

```
1919 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1922 Вызывает OnStartSourceControlOperation(InOperation, Message)
1924 Если (InConcurrency == EConcurrency::Asynchronous)
1927   Объявляет — TWeakPtr<SSourceControlChangelistsWidget> ThisWeak(StaticCastSharedRef<SSourceControlChangelistsWidget>(AsShared()));
1929   Вызывает SourceControlProvider.Execute(InOperation, MoveTemp(InChangelist), InFiles, InConcurrency, FSourceControlOperationComplete::CreateLambda( [ThisWeak, InOperationCompleteDelegate](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (TSharedPtr<SSourceControlChangelistsWidget> ThisPtr = ThisWeak.Pin()) { InOperationCompleteDelegate.ExecuteIfBound(Operation, InResult); ThisPtr->OnEndSourceControlOperation(Operation, InResult); } }))
1939 Иначе
1941   Вызывает SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(Message, [&]() { ECommandResult::Type Result = SourceControlProvider.Execute(InOperation, InChangelist, InFiles, InConcurrency, InOperationCompleteDelegate); OnEndSourceControlOperation(InOperation, Result); })
```

<a id="sym-1102361"></a>

## SSourceControlChangelistsWidget::Execute::__anon377d403c3802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1931 · function

```
SSourceControlChangelistsWidget::Execute::__anon377d403c3802(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 1931–1937

```
1930 Захват лямбды — [ThisWeak, InOperationCompleteDelegate]
1932 Если (TSharedPtr<SSourceControlChangelistsWidget> ThisPtr = ThisWeak.Pin())
1934   Вызывает InOperationCompleteDelegate.ExecuteIfBound(Operation, InResult)
1935   Вызывает ThisPtr->OnEndSourceControlOperation(Operation, InResult)
```

<a id="sym-1102362"></a>

## SSourceControlChangelistsWidget::Execute::__anon377d403c3902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1942 · function

```
SSourceControlChangelistsWidget::Execute::__anon377d403c3902()
```

Лямбда AST · строки 1942–1945

```
1941 Захват лямбды — [&]
1943 Объявляет — ECommandResult::Type Result = SourceControlProvider.Execute(InOperation, InChangelist, InFiles, InConcurrency, InOperationCompleteDelegate);
1944 Вызывает OnEndSourceControlOperation(InOperation, Result)
```

<a id="sym-1102363"></a>

## SSourceControlChangelistsWidget::ExecuteUncontrolledChangelistOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1949 · function

```
void SSourceControlChangelistsWidget::ExecuteUncontrolledChangelistOperation(const FText & Message,const TFunction<void ()> & UncontrolledOperation)
```

Передаёт управление SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper с аргументами Message, UncontrolledOperation. Сам вызов записан как отдельная инструкция.

AST · строки 1949–1952

```
1951 Вызывает SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(Message, UncontrolledOperation)
```

<a id="sym-1102364"></a>

## SSourceControlChangelistsWidget::OnStartSourceControlOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1954 · function

```
void SSourceControlChangelistsWidget::OnStartSourceControlOperation(TSharedRef<ISourceControlOperation> Operation,const FText & Message)
```

Выполняет присваивание RefreshStatus из Message. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1954–1957

```
1956 Записывает в RefreshStatus значение Message
```

<a id="sym-1102365"></a>

## SSourceControlChangelistsWidget::OnEndSourceControlOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1959 · function

```
void SSourceControlChangelistsWidget::OnEndSourceControlOperation(const TSharedRef<ISourceControlOperation> & Operation,ECommandResult::Type InType)
```

AST · строки 1959–1962

```
1961 Записывает в RefreshStatus значение FText::GetEmpty()
```

<a id="sym-1102366"></a>

## SSourceControlChangelistsWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 1964 · function

```
FReply SSourceControlChangelistsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1964–1999

```
1966 Объявляет — FText FailureMessage;
1967 Если (InKeyEvent.GetKey() == EKeys::Enter)
1970   Если (CanSubmitChangelist(&FailureMessage))
1972     Вызывает OnSubmitChangelist()
1974   Иначе
1976     Объявляет — FText Title(LOCTEXT("Cannot_Submit_Changelist_From_Key_Title", "Cannot Submit Changelist"));
1977     Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, FailureMessage, Title)
1980   Возвращает FReply::Handled()
1982 Иначе
1982   Если (InKeyEvent.GetKey() == EKeys::Delete)
1985     Если (CanDeleteChangelist(&FailureMessage))
1987       Вызывает OnDeleteChangelist()
1989     Иначе
1991       Объявляет — FText Title(LOCTEXT("Cannot_Delete_Changelist_From_Key_Title", "Cannot Delete Changelist"));
1992       Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, FailureMessage, Title)
1995     Возвращает FReply::Handled()
1998 Возвращает FReply::Unhandled()
```

<a id="sym-1102367"></a>

## SSourceControlChangelistsWidget::OnNewChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2001 · function

```
void SSourceControlChangelistsWidget::OnNewChangelist()
```

AST · строки 2001–2029

```
2003 Объявляет — FText ChangelistDescription;
2004 Объявляет — bool bOk = GetChangelistDescription( nullptr, LOCTEXT("SourceControl.Changelist.New.Title", "New Changelist..."), LOCTEXT("SourceControl.Changelist.New.Label", "Enter a description for the changelist:"), ChangelistDescription);
2010 Если (!bOk)
2012   Завершает вызов без значения
2015 Объявляет — TSharedRef<FNewChangelist> NewChangelistOperation = ISourceControlOperation::Create<FNewChangelist>();
2016 Вызывает NewChangelistOperation->SetDescription(ChangelistDescription)
2017 Вызывает Execute(LOCTEXT("Creating_Changelist", "Creating changelist..."), NewChangelistOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Create_Changelist_Succeeded", "Changelist successfully created."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Create_Changelist_Failed", "Failed to create the changelist."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102368"></a>

## SSourceControlChangelistsWidget::OnNewChangelist::__anon377d403c3a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2019 · function

```
SSourceControlChangelistsWidget::OnNewChangelist::__anon377d403c3a02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2019–2028

```
2018 Захват лямбды — []
2020 Если (InResult == ECommandResult::Succeeded)
2022   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Create_Changelist_Succeeded", "Changelist successfully created."), SNotificationItem::CS_Success)
2024 Иначе
2024   Если (InResult == ECommandResult::Failed)
2026     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Create_Changelist_Failed", "Failed to create the changelist."), SNotificationItem::CS_Fail)
```

<a id="sym-1102369"></a>

## SSourceControlChangelistsWidget::OnDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2031 · function

```
void SSourceControlChangelistsWidget::OnDeleteChangelist()
```

AST · строки 2031–2052

```
2033 Если (GetCurrentChangelist() == nullptr)
2035   Завершает вызов без значения
2038 Объявляет — TSharedRef<FDeleteChangelist> DeleteChangelistOperation = ISourceControlOperation::Create<FDeleteChangelist>();
2040 Вызывает Execute(LOCTEXT("Deleting_Changelist", "Deleting changelist..."), DeleteChangelistOperation, GetCurrentChangelist(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Changelist_Succeeded", "Changelist successfully deleted."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Changelist_Failed", "Failed to delete the selected changelist."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102370"></a>

## SSourceControlChangelistsWidget::OnDeleteChangelist::__anon377d403c3b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2042 · function

```
SSourceControlChangelistsWidget::OnDeleteChangelist::__anon377d403c3b02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2042–2051

```
2041 Захват лямбды — []
2043 Если (InResult == ECommandResult::Succeeded)
2045   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Changelist_Succeeded", "Changelist successfully deleted."), SNotificationItem::CS_Success)
2047 Иначе
2047   Если (InResult == ECommandResult::Failed)
2049     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Changelist_Failed", "Failed to delete the selected changelist."), SNotificationItem::CS_Fail)
```

<a id="sym-1102371"></a>

## SSourceControlChangelistsWidget::CanDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2054 · function

```
bool SSourceControlChangelistsWidget::CanDeleteChangelist() const
```

Возвращает результат CanDeleteChangelist с аргументами /*OutFailureMessage*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2054–2057

```
2056 Возвращает CanDeleteChangelist(/*OutFailureMessage*/nullptr)
```

<a id="sym-1102372"></a>

## SSourceControlChangelistsWidget::CanDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2059 · function

```
bool SSourceControlChangelistsWidget::CanDeleteChangelist(FText * OutFailureMessage) const
```

AST · строки 2059–2088

```
2061 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetCurrentChangelistState();
2063 Если (ChangelistState == nullptr)
2065   Если (OutFailureMessage)
2067     Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Delete_No_Changelist", "No changelist selected.")
2069   Возвращает false
2071 Иначе
2071   Если (!ChangelistState->GetChangelist()->CanDelete())
2073     Если (OutFailureMessage)
2075       Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Delete_Changelist_Not_Deletable", "The selected changelist cannot be deleted.")
2077     Возвращает false
2079   Иначе
2079     Если (ChangelistState->GetFilesStatesNum() > 0 || ChangelistState->GetShelvedFilesStatesNum() > 0)
2081       Если (OutFailureMessage)
2083         Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Delete_Changelist_Not_Empty", "The changelist is not empty.")
2085       Возвращает false
2087 Возвращает true
```

<a id="sym-1102373"></a>

## SSourceControlChangelistsWidget::OnEditChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2090 · function

```
void SSourceControlChangelistsWidget::OnEditChangelist()
```

AST · строки 2090–2113

```
2092 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetCurrentChangelistState();
2094 Если (ChangelistState == nullptr)
2096   Завершает вызов без значения
2099 Объявляет — FText NewChangelistDescription = ChangelistState->GetDescriptionText();
2101 Объявляет — bool bOk = GetChangelistDescription( nullptr, LOCTEXT("SourceControl.Changelist.New.Title2", "Edit Changelist..."), LOCTEXT("SourceControl.Changelist.New.Label2", "Enter a new description for the changelist:"), NewChangelistDescription);
2107 Если (!bOk)
2109   Завершает вызов без значения
2112 Вызывает EditChangelistDescription(NewChangelistDescription, ChangelistState)
```

<a id="sym-1102374"></a>

## SSourceControlChangelistsWidget::OnRevertUnchanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2115 · function

```
void SSourceControlChangelistsWidget::OnRevertUnchanged()
```

AST · строки 2115–2131

```
2117 Объявляет — TSharedRef<FRevertUnchanged> RevertUnchangedOperation = ISourceControlOperation::Create<FRevertUnchanged>();
2118 Вызывает Execute(LOCTEXT("Reverting_Unchanged_Files", "Reverting unchanged file(s)..."), RevertUnchangedOperation, GetChangelistFromSelection(), GetSelectedFiles(), EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InType) { // NOTE: This operation message should tell how many files were reverted and how many weren't. if (Operation->GetResultInfo().ErrorMessages.Num() == 0) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Unchanged_Files_Succeeded", "Unchanged files were reverted."), SNotificationItem::CS_Success); } else if (InType == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Unchanged_Files_Failed", "Failed to revert unchanged files."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102375"></a>

## SSourceControlChangelistsWidget::OnRevertUnchanged::__anon377d403c3c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2120 · function

```
SSourceControlChangelistsWidget::OnRevertUnchanged::__anon377d403c3c02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InType)
```

Лямбда AST · строки 2120–2130

```
2119 Захват лямбды — []
2122 Если (Operation->GetResultInfo().ErrorMessages.Num() == 0)
2124   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Unchanged_Files_Succeeded", "Unchanged files were reverted."), SNotificationItem::CS_Success)
2126 Иначе
2126   Если (InType == ECommandResult::Failed)
2128     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Unchanged_Files_Failed", "Failed to revert unchanged files."), SNotificationItem::CS_Fail)
```

<a id="sym-1102376"></a>

## SSourceControlChangelistsWidget::CanRevertUnchanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2133 · function

```
bool SSourceControlChangelistsWidget::CanRevertUnchanged()
```

AST · строки 2133–2136

```
2135 Возвращает HasFilesSelected() || (GetCurrentChangelistState() && GetCurrentChangelistState()->GetFilesStatesNum() > 0)
```

<a id="sym-1102377"></a>

## SSourceControlChangelistsWidget::OnRevert

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2138 · function

```
void SSourceControlChangelistsWidget::OnRevert()
```

AST · строки 2138–2242

```
2140 Объявляет — FText DialogText;
2141 Объявляет — FText DialogTitle;
2143 Объявляет — TArray<FString> SelectedControlledFiles;
2144 Объявляет — TArray<FString> SelectedUncontrolledFiles;
2146 Вызывает GetSelectedFiles(SelectedControlledFiles, SelectedUncontrolledFiles)
2149 Объявляет — const bool bApplyOnChangelist = (SelectedControlledFiles.Num() == 0 && SelectedUncontrolledFiles.Num() == 0);
2151 Если (bApplyOnChangelist)
2153   Записывает в DialogText значение LOCTEXT("SourceControl_ConfirmRevertChangelist", "Are you sure you want to revert this changelist?")
2154   Записывает в DialogTitle значение LOCTEXT("SourceControl_ConfirmRevertChangelist_Title", "Confirm changelist revert")
2156 Иначе
2158   Записывает в DialogText значение LOCTEXT("SourceControl_ConfirmRevertFiles", "Are you sure you want to revert the selected files?")
2159   Записывает в DialogTitle значение LOCTEXT("SourceControl_ConfirmReverFiles_Title", "Confirm files revert")
2162 Объявляет — EAppReturnType::Type UserConfirmation = FMessageDialog::Open(EAppMsgType::OkCancel, EAppReturnType::Ok, DialogText, DialogTitle);
2164 Если (UserConfirmation != EAppReturnType::Ok)
2166   Завершает вызов без значения
2170 Если (TSharedPtr<ISourceControlChangelist> SelectedChangelist = GetChangelistFromSelection())
2173   Если (SelectedControlledFiles.IsEmpty())
2176     Если (FSourceControlChangelistStatePtr ChangelistState = ISourceControlModule::Get().GetProvider().GetState(SelectedChangelist.ToSharedRef(), EStateCacheUsage::Use))
2178       Вызывает Algo::Transform(ChangelistState->GetFilesStates(), SelectedControlledFiles, [](const FSourceControlStateRef& FileState) { return FileState->GetFilename(); })
2185   Если (!SelectedControlledFiles.IsEmpty())
2187     Объявляет — TArray<FString> PackageFiles;
2188     Объявляет — TArray<FString> NonPackageFiles;
2189     Перебор — for (const FString& Filename : SelectedControlledFiles)
2191       Если (FPackageName::IsPackageFilename(Filename))
2193         Вызывает PackageFiles.Emplace(Filename)
2195       Иначе
2197         Вызывает NonPackageFiles.Emplace(Filename)
2201     Вызывает SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(LOCTEXT("Reverting_Files", "Reverting file(s)..."), [&PackageFiles, &NonPackageFiles]() { const bool bRevertAll = false; const bool bReloadWorld = AreWorldReloadsAllowed(); if ((PackageFiles.Num() == 0 || SourceControlHelpers::RevertAndReloadPackages(PackageFiles, bRevertAll, bReloadWorld)) && (NonPackageFiles.Num() == 0 || SourceControlHelpers::RevertFiles(NonPackageFiles))) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Files_Succeeded", "The selected file(s) were reverted."), SNotificationItem::CS_Success); } else { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Files_Failed", "Failed to revert the selected file(s)."), SNotificationItem::CS_Fail); } })
2217 Иначе
2217   Если (TSharedPtr<FUncontrolledChangelistState> SelectedUncontrolledChangelist = GetCurrentUncontrolledChangelistState())
2220     Если (SelectedUncontrolledFiles.IsEmpty())
2222       Вызывает Algo::Transform(SelectedUncontrolledChangelist->GetFilesStates(), SelectedUncontrolledFiles, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
2226     Если (!SelectedUncontrolledFiles.IsEmpty())
2228       Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Reverting_Uncontrolled_Files", "Reverting uncontrolled files..."), [&SelectedUncontrolledFiles]() { if (FUncontrolledChangelistsModule::Get().OnRevert(SelectedUncontrolledFiles)) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Uncontrolled_Files_Succeeded", "The selected uncontrolled file(s) were reverted."), SNotificationItem::CS_Success); } else { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Uncontrolled_Files_Failed", "Failed to revert the selected uncontrolled file(s)."), SNotificationItem::CS_Fail); } })
```

<a id="sym-1102378"></a>

## SSourceControlChangelistsWidget::OnRevert::__anon377d403c3d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2179 · function

```
SSourceControlChangelistsWidget::OnRevert::__anon377d403c3d02(const FSourceControlStateRef& FileState)
```

Лямбда AST · строки 2179–2181

```
2178 Захват лямбды — []
2180 Возвращает FileState->GetFilename()
```

<a id="sym-1102379"></a>

## SSourceControlChangelistsWidget::OnRevert::__anon377d403c3e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2202 · function

```
SSourceControlChangelistsWidget::OnRevert::__anon377d403c3e02()
```

Лямбда AST · строки 2202–2214

```
2201 Захват лямбды — [&PackageFiles, &NonPackageFiles]
2203 Объявляет — const bool bRevertAll = false;
2204 Объявляет — const bool bReloadWorld = AreWorldReloadsAllowed();
2206 Если ((PackageFiles.Num() == 0 || SourceControlHelpers::RevertAndReloadPackages(PackageFiles, bRevertAll, bReloadWorld)) && (NonPackageFiles.Num() == 0 || SourceControlHelpers::RevertFiles(NonPackageFiles)))
2208   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Files_Succeeded", "The selected file(s) were reverted."), SNotificationItem::CS_Success)
2210 Иначе
2212   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Files_Failed", "Failed to revert the selected file(s)."), SNotificationItem::CS_Fail)
```

<a id="sym-1102380"></a>

## SSourceControlChangelistsWidget::OnRevert::__anon377d403c3f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2222 · function

```
SSourceControlChangelistsWidget::OnRevert::__anon377d403c3f02(const FSourceControlStateRef& State)
```

Лямбда AST · строки 2222–2222

```
2222 Захват лямбды — []
2222 Возвращает State->GetFilename()
```

<a id="sym-1102381"></a>

## SSourceControlChangelistsWidget::OnRevert::__anon377d403c4002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2229 · function

```
SSourceControlChangelistsWidget::OnRevert::__anon377d403c4002()
```

Лямбда AST · строки 2229–2238

```
2228 Захват лямбды — [&SelectedUncontrolledFiles]
2230 Если (FUncontrolledChangelistsModule::Get().OnRevert(SelectedUncontrolledFiles))
2232   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Uncontrolled_Files_Succeeded", "The selected uncontrolled file(s) were reverted."), SNotificationItem::CS_Success)
2234 Иначе
2236   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Revert_Uncontrolled_Files_Failed", "Failed to revert the selected uncontrolled file(s)."), SNotificationItem::CS_Fail)
```

<a id="sym-1102382"></a>

## SSourceControlChangelistsWidget::CanRevert

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2244 · function

```
bool SSourceControlChangelistsWidget::CanRevert()
```

AST · строки 2244–2252

```
2246 Объявляет — FSourceControlChangelistStatePtr CurrentChangelistState = GetCurrentChangelistState();
2247 Объявляет — FUncontrolledChangelistStatePtr CurrentUncontrolledChangelistState = GetCurrentUncontrolledChangelistState();
2249 Возвращает HasFilesSelected() || (CurrentChangelistState.IsValid() && CurrentChangelistState->GetFilesStatesNum() > 0) || (CurrentUncontrolledChangelistState.IsValid() && CurrentUncontrolledChangelistState->GetFilesStates().Num() > 0)
```

<a id="sym-1102383"></a>

## SSourceControlChangelistsWidget::OnShelve

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2254 · function

```
void SSourceControlChangelistsWidget::OnShelve()
```

AST · строки 2254–2294

```
2256 Объявляет — FSourceControlChangelistStatePtr CurrentChangelist = GetChangelistStateFromSelection();
2258 Если (!CurrentChangelist)
2260   Завершает вызов без значения
2263 Объявляет — FText ChangelistDescription = CurrentChangelist->GetDescriptionText();
2265 Если (ChangelistDescription.IsEmptyOrWhitespace())
2267   Объявляет — bool bOk = GetChangelistDescription( nullptr, LOCTEXT("SourceControl.Changelist.NewShelve", "Shelving files..."), LOCTEXT("SourceControl.Changelist.NewShelve.Label", "Enter a description for the changelist holding the shelve:"), ChangelistDescription);
2273   Если (!bOk)
2276     Завершает вызов без значения
2280 Объявляет — TSharedRef<FShelve> ShelveOperation = ISourceControlOperation::Create<FShelve>();
2281 Вызывает ShelveOperation->SetDescription(ChangelistDescription)
2282 Вызывает Execute(LOCTEXT("Shelving_Files", "Shelving file(s)..."), ShelveOperation, CurrentChangelist->GetChangelist(), GetSelectedFiles(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Shelve_Files_Succeeded", "The selected file(s) were shelved."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Shelve_Files_Failed", "Failed to shelved the selected file(s)."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102384"></a>

## SSourceControlChangelistsWidget::OnShelve::__anon377d403c4102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2284 · function

```
SSourceControlChangelistsWidget::OnShelve::__anon377d403c4102(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2284–2293

```
2283 Захват лямбды — []
2285 Если (InResult == ECommandResult::Succeeded)
2287   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Shelve_Files_Succeeded", "The selected file(s) were shelved."), SNotificationItem::CS_Success)
2289 Иначе
2289   Если (InResult == ECommandResult::Failed)
2291     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Shelve_Files_Failed", "Failed to shelved the selected file(s)."), SNotificationItem::CS_Fail)
```

<a id="sym-1102385"></a>

## SSourceControlChangelistsWidget::OnUnshelve

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2296 · function

```
void SSourceControlChangelistsWidget::OnUnshelve()
```

AST · строки 2296–2347

```
2298 Объявляет — FSourceControlChangelistPtr Changelist = GetChangelistFromSelection();
2299 Объявляет — TArray<FString> Files = GetSelectedShelvedFiles();
2301 Объявляет — const FText TextMessage = FText::Format(LOCTEXT("Unshelving_Files", "Unshelving {0}|plural(one=file,other=files)..."), Files.Num());
2302 Объявляет — const FText TextSucceeded = FText::Format(LOCTEXT("Unshelve_Files_Succeeded", "The selected {0}|plural(one=file,other=files) were unshelved."), Files.Num());
2303 Объявляет — const FText TextFailed = FText::Format(LOCTEXT("Unshelve_Files_Failed", "Failed to unshelved the selected {0}|plural(one=file,other=files)."), Files.Num());
2305 Объявляет — int32 NumPackageFiles = Algo::CountIf(Files, [](const FString& File) -> bool { return FPackageName::IsPackageFilename(File); });
2306 Если (NumPackageFiles > 0)
2308   Вызывает SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(TextMessage, [TextSucceeded, TextFailed, Changelist, Files]() { auto UnshelveOperation = [Changelist, Files](const TArray<FString>& InFilenames) -> bool { return ISourceControlModule::Get().GetProvider().Execute(ISourceControlOperation::Create<FUnshelve>(), Changelist, Files) == ECommandResult::Succeeded; }; const bool bReloadWorld = AreWorldReloadsAllowed(); const bool bInteractive = false; if (SourceControlHelpers::ApplyOperationAndReloadPackages(Files, UnshelveOperation, bReloadWorld, bInteractive)) { SSourceControlCommon::DisplaySourceControlOperationNotification(TextSucceeded, SNotificationItem::CS_Success); } else { SSourceControlCommon::DisplaySourceControlOperationNotification(TextFailed, SNotificationItem::CS_Fail); } } )
2331 Иначе
2333   Объявляет — TSharedRef<FUnshelve> UnshelveOperation = ISourceControlOperation::Create<FUnshelve>();
2334   Вызывает Execute(TextMessage, UnshelveOperation, Changelist, Files, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [TextSucceeded, TextFailed](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(TextSucceeded, SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(TextFailed, SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102386"></a>

## SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2305 · function

```
bool SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4202(const FString& File)
```

Лямбда AST · строки 2305–2305

```
2305 Захват лямбды — []
2305 Возвращает FPackageName::IsPackageFilename(File)
```

<a id="sym-1102387"></a>

## SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2310 · function

```
SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4302()
```

Лямбда AST · строки 2310–2328

```
2309 Захват лямбды — [TextSucceeded, TextFailed, Changelist, Files]
2311 Объявляет — auto UnshelveOperation = [Changelist, Files](const TArray<FString>& InFilenames) -> bool { return ISourceControlModule::Get().GetProvider().Execute(ISourceControlOperation::Create<FUnshelve>(), Changelist, Files) == ECommandResult::Succeeded; };
2317 Объявляет — const bool bReloadWorld = AreWorldReloadsAllowed();
2318 Объявляет — const bool bInteractive = false;
2320 Если (SourceControlHelpers::ApplyOperationAndReloadPackages(Files, UnshelveOperation, bReloadWorld, bInteractive))
2322   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(TextSucceeded, SNotificationItem::CS_Success)
2324 Иначе
2326   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(TextFailed, SNotificationItem::CS_Fail)
```

<a id="sym-1102388"></a>

## SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4302::__anon377d403c4402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2313 · function

```
bool SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4302::__anon377d403c4402(const TArray<FString>& InFilenames)
```

Лямбда AST · строки 2313–2315

```
2312 Захват лямбды — [Changelist, Files]
2314 Возвращает ISourceControlModule::Get().GetProvider().Execute(ISourceControlOperation::Create<FUnshelve>(), Changelist, Files) == ECommandResult::Succeeded
```

<a id="sym-1102389"></a>

## SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2336 · function

```
SSourceControlChangelistsWidget::OnUnshelve::__anon377d403c4502(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2336–2345

```
2335 Захват лямбды — [TextSucceeded, TextFailed]
2337 Если (InResult == ECommandResult::Succeeded)
2339   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(TextSucceeded, SNotificationItem::CS_Success)
2341 Иначе
2341   Если (InResult == ECommandResult::Failed)
2343     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(TextFailed, SNotificationItem::CS_Fail)
```

<a id="sym-1102390"></a>

## SSourceControlChangelistsWidget::OnDeleteShelvedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2349 · function

```
void SSourceControlChangelistsWidget::OnDeleteShelvedFiles()
```

AST · строки 2349–2364

```
2351 Объявляет — TSharedRef<FDeleteShelved> DeleteShelvedOperation = ISourceControlOperation::Create<FDeleteShelved>();
2352 Вызывает Execute(LOCTEXT("Deleting_Shelved_Files", "Deleting shelved file(s)..."), DeleteShelvedOperation, GetChangelistFromSelection(), GetSelectedShelvedFiles(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateLambda( [](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Shelved_Files_Succeeded", "The selected shelved file(s) were deleted."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Shelved_Files_Failed", "Failed to delete the selected shelved file(s)."), SNotificationItem::CS_Fail); } }))
```

<a id="sym-1102391"></a>

## SSourceControlChangelistsWidget::OnDeleteShelvedFiles::__anon377d403c4602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2354 · function

```
SSourceControlChangelistsWidget::OnDeleteShelvedFiles::__anon377d403c4602(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2354–2363

```
2353 Захват лямбды — []
2355 Если (InResult == ECommandResult::Succeeded)
2357   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Shelved_Files_Succeeded", "The selected shelved file(s) were deleted."), SNotificationItem::CS_Success)
2359 Иначе
2359   Если (InResult == ECommandResult::Failed)
2361     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Delete_Shelved_Files_Failed", "Failed to delete the selected shelved file(s)."), SNotificationItem::CS_Fail)
```

<a id="sym-1102392"></a>

## GetChangelistValidationResult

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2366 · function

```
bool GetChangelistValidationResult(FSourceControlChangelistPtr InChangelist,FString & OutValidationTitleText,FString & OutValidationWarningsText,FString & OutValidationErrorsText)
```

AST · строки 2366–2432

```
2368 Объявляет — FSourceControlPreSubmitChangelistValidationExDelegate ValidationDelegate = ISourceControlModule::Get().GetRegisteredPreSubmitChangelistValidationEx();
2370 Объявляет — FSourceControlValidationDelegateResult ValidationResult;
2372 Объявляет — bool bValidationResult = true;
2374 Если (ValidationDelegate.ExecuteIfBound(InChangelist, ValidationResult))
2376   Объявляет — EMessageSeverity::Type MessageSeverity = EMessageSeverity::Info;
2378   Если (ValidationResult.Result == EDataValidationResult::Invalid || ValidationResult.Errors.Num() > 0)
2380     Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.ChangelistValidationError", "Changelist validation failed!").ToString()
2381     Записывает в bValidationResult значение false
2382     Записывает в MessageSeverity значение EMessageSeverity::Error
2384   Иначе
2384     Если (ValidationResult.Result == EDataValidationResult::NotValidated || ValidationResult.Warnings.Num() > 0)
2386       Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.ChangelistValidationWarning", "Changelist validation has warnings!").ToString()
2387       Записывает в MessageSeverity значение EMessageSeverity::Warning
2389     Иначе
2391       Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.ChangelistValidationSuccess", "Changelist validation successful!").ToString()
2394   Объявляет — auto AppendInfo = [](const TArray<FText>& Info, const FText& HeaderFormat, const FText& OverflowFormat, FString& OutText) { const int32 MaxNumLinesDisplayed = 5; int32 NumLinesDisplayed = 0; if (Info.Num() > 0) { if (OutText.Len() > 0) { OutText += LINE_TERMINATOR; } FFormatNamedArguments Args; Args.Add(TEXT("Count"), Info.Num()); OutText += FText::Format(HeaderFormat, Args).ToString(); for (const FText& Line : Info) { if (NumLinesDisplayed >= MaxNumLinesDisplayed) { OutText += LINE_TERMINATOR; OutText += OverflowFormat.ToString(); break; } OutText += LINE_TERMINATOR; OutText += Line.ToString(); ++NumLinesDisplayed; } } };
2427   Вызывает AppendInfo(ValidationResult.Errors, LOCTEXT("ValidationErrorsHeader", "Encountered {Count} {Count}|plural(one=error,other=errors):"), LOCTEXT("ValidationErrorsOverflow", "See log for complete list of errors"), OutValidationErrorsText)
2428   Вызывает AppendInfo(ValidationResult.Warnings, LOCTEXT("ValidationWarningsHeader", "Encountered {Count} {Count}|plural(one=warning,other=warnings):"), LOCTEXT("ValidationWarningsOverflow", "See log for complete list of warnings"), OutValidationWarningsText)
2431 Возвращает bValidationResult
```

<a id="sym-1102393"></a>

## GetChangelistValidationResult::__anon377d403c4702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2395 · function

```
GetChangelistValidationResult::__anon377d403c4702(const TArray<FText>& Info, const FText& HeaderFormat, const FText& OverflowFormat, FString& OutText)
```

Лямбда AST · строки 2395–2425

```
2394 Захват лямбды — []
2396 Объявляет — const int32 MaxNumLinesDisplayed = 5;
2397 Объявляет — int32 NumLinesDisplayed = 0;
2399 Если (Info.Num() > 0)
2401   Если (OutText.Len() > 0)
2403     Обновляет OutText операцией += с LINE_TERMINATOR
2406   Объявляет — FFormatNamedArguments Args;
2407   Вызывает Args.Add(TEXT("Count"), Info.Num())
2408   Обновляет OutText операцией += с FText::Format(HeaderFormat, Args).ToString()
2410   Перебор — for (const FText& Line : Info)
2412     Если (NumLinesDisplayed >= MaxNumLinesDisplayed)
2414       Обновляет OutText операцией += с LINE_TERMINATOR
2415       Обновляет OutText операцией += с OverflowFormat.ToString()
2416       Выходит из ближайшего цикла или switch — break;
2419     Обновляет OutText операцией += с LINE_TERMINATOR
2420     Обновляет OutText операцией += с Line.ToString()
2422     Операция — ++NumLinesDisplayed
```

<a id="sym-1102394"></a>

## GetOnPresubmitResult

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2434 · function

```
bool GetOnPresubmitResult(FSourceControlChangelistStatePtr Changelist,FChangeListDescription & Description)
```

AST · строки 2434–2456

```
2436 Объявляет — const TArray<FSourceControlStateRef>& FileStates = Changelist->GetFilesStates();
2438 Объявляет — FText FailureMsg;
2439 Если (!TryToVirtualizeFilesToSubmit(FileStates, Description.Description, FailureMsg))
2442   Объявляет — FNotificationInfo Info(FailureMsg);
2444   Записывает в Info.Text значение LOCTEXT("SCC_Checkin_Failed", "Failed to check in files!")
2445   Записывает в Info.ExpireDuration значение 8.0f
2446   Записывает в Info.HyperlinkText значение LOCTEXT("SCC_Checkin_ShowLog", "Show Message Log")
2447   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FMessageLog("SourceControl").Open(EMessageSeverity::Error, true); })
2449   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2450   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
2452   Возвращает false
2455 Возвращает true
```

<a id="sym-1102395"></a>

## GetOnPresubmitResult::__anon377d403c4802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2447 · function

```
GetOnPresubmitResult::__anon377d403c4802()
```

Лямбда AST · строки 2447–2447

```
2447 Захват лямбды — []
2447 Вызывает FMessageLog("SourceControl").Open(EMessageSeverity::Error, true)
```

<a id="sym-1102396"></a>

## SSourceControlChangelistsWidget::OnSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2458 · function

```
void SSourceControlChangelistsWidget::OnSubmitChangelist()
```

AST · строки 2458–2639

```
2460 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetCurrentChangelistState();
2462 Если (!ChangelistState)
2464   Завершает вызов без значения
2468 Если (ISourceControlWindowsModule::Get().SubmitOverrideDelegate.IsBound())
2471   Объявляет — const FString Identifier = ChangelistState->GetChangelist()->GetIdentifier();
2473   Объявляет — SSubmitOverrideParameters SubmitOverrideParameters;
2474   Записывает в SubmitOverrideParameters.Description значение ChangelistState->GetDescriptionText().ToString()
2475   Вызывает SubmitOverrideParameters.ToSubmit.SetSubtype<FString>(Identifier)
2477   Объявляет — FSubmitOverrideReply SubmitOverrideReply = ISourceControlWindowsModule::Get().SubmitOverrideDelegate.Execute(SubmitOverrideParameters);
2479   Выбор ветви — switch (SubmitOverrideReply)
2482     Ветка FSubmitOverrideReply::Handled
2484       Объявляет — FNotificationInfo Info(LOCTEXT("SCC_Checkin_SubmitOverride_Succeeded", "Successfully invoked the submit override!"));
2486       Записывает в Info.Text значение LOCTEXT("SCC_Checkin_SubmitOverride_Succeeded", "Successfully invoked the submit override!")
2487       Записывает в Info.ExpireDuration значение 8.0f
2488       Записывает в Info.HyperlinkText значение LOCTEXT("SCC_Checkin_ShowLog", "Show Message Log")
2489       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FMessageLog("SourceControl").Open(EMessageSeverity::Warning, true); })
2491       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2492       Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
2494       Вызывает this->OnRefreshUI(ERefreshFlags::SourceControlChangelists)
2495       Завершает вызов без значения
2499     Ветка FSubmitOverrideReply::Error
2501       Объявляет — FNotificationInfo Info(LOCTEXT("SCC_Checkin_SubmitOverride_Failed", "Failed to invoke the submit override!"));
2503       Записывает в Info.Text значение LOCTEXT("SCC_Checkin_SubmitOverride_Failed", "Failed to invoke the submit override!")
2504       Записывает в Info.ExpireDuration значение 8.0f
2505       Записывает в Info.HyperlinkText значение LOCTEXT("SCC_Checkin_ShowLog", "Show Message Log")
2506       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FMessageLog("SourceControl").Open(EMessageSeverity::Error, true); })
2508       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2509       Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
2511       Вызывает this->OnRefreshUI(ERefreshFlags::SourceControlChangelists)
2512       Завершает вызов без значения
2516     Ветка FSubmitOverrideReply::ProviderNotSupported
2517     Ветка default
2519       Выходит из ближайшего цикла или switch — break;
2523 Объявляет — FString ChangelistValidationTitle;
2524 Объявляет — FString ChangelistValidationWarningsText;
2525 Объявляет — FString ChangelistValidationErrorsText;
2526 Объявляет — bool bValidationResult = GetChangelistValidationResult(ChangelistState->GetChangelist(), ChangelistValidationTitle, ChangelistValidationWarningsText, ChangelistValidationErrorsText);
2529 Объявляет — const FText CurrentChangelistDescription = ChangelistState->GetDescriptionText();
2530 Объявляет — const bool bAskForChangelistDescription = (CurrentChangelistDescription.IsEmptyOrWhitespace());
2533 Объявляет — FText ChangelistDescriptionToSubmit = UpdateChangelistDescriptionToSubmitIfNeeded(bValidationResult, CurrentChangelistDescription);
2536 Объявляет — FText UserEditChangelistDescription = ChangelistDescriptionToSubmit;
2539 Объявляет — FSubmitTitleOverrideParameters SubmitTitleOverrideParameters;
2540 Вызывает SubmitTitleOverrideParameters.ToSubmit.SetSubtype<FString>(ChangelistState->GetChangelist()->GetIdentifier())
2542 Объявляет — const FText Title = ISourceControlWindowsModule::Get().SubmitTitleOverrideDelegate.IsBound() ? ISourceControlWindowsModule::Get().SubmitTitleOverrideDelegate.Execute(SubmitTitleOverrideParameters) : NSLOCTEXT("SourceControl.ConfirmSubmit", "Title", "Confirm Submit");
2546 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(Title) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(800, 700)) .SupportsMaximize(true) .SupportsMinimize(false);
2553 Объявляет — TSharedRef<SSourceControlSubmitWidget> SourceControlWidget = SNew(SSourceControlSubmitWidget) .ParentWindow(NewWindow) .Items(ChangelistState->GetFilesStates()) .Description(ChangelistDescriptionToSubmit) .ChangeValidationResult(ChangelistValidationTitle) .ChangeValidationWarnings(ChangelistValidationWarningsText) .ChangeValidationErrors(ChangelistValidationErrorsText) .AllowDescriptionChange(true) .AllowUncheckFiles(false) .AllowKeepCheckedOut(true) .AllowSubmit(bValidationResult) .AllowSaveAndClose(true);
2567 Вызывает NewWindow->SetContent( SourceControlWidget )
2571 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, NULL)
2573 Объявляет — bool bSaveDescriptionOnSubmitFailure = false;
2574 Объявляет — bool bCheckinSuccess = false;
2576 Если (SourceControlWidget->GetResult() == ESubmitResults::SUBMIT_ACCEPTED)
2578   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2579   Объявляет — FChangeListDescription Description;
2580   Объявляет — TSharedRef<FCheckIn> SubmitChangelistOperation = ISourceControlOperation::Create<FCheckIn>();
2581   Вызывает SubmitChangelistOperation->SetKeepCheckedOut(SourceControlWidget->WantToKeepCheckedOut())
2584   Вызывает SourceControlWidget->FillChangeListDescription(Description)
2585   Записывает в UserEditChangelistDescription значение Description.Description
2588   Если (GetOnPresubmitResult(ChangelistState, Description))
2591     Если (!ChangelistDescriptionToSubmit.EqualTo(Description.Description))
2593       Вызывает SubmitChangelistOperation->SetDescription(UpdateChangelistDescriptionToSubmitIfNeeded(bValidationResult, Description.Description))
2595     Иначе
2597       Вызывает SubmitChangelistOperation->SetDescription(Description.Description)
2600     Вызывает Execute(LOCTEXT("Submitting_Changelist", "Submitting changelist..."), SubmitChangelistOperation, ChangelistState->GetChangelist(), EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [&SubmitChangelistOperation, &bCheckinSuccess](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { TOptional<FNotificationInfo> NotificationInfo = SSourceControlCommon::ConstructSourceControlOperationNotification(SubmitChangelistOperation->GetSuccessMessage()); if (NotificationInfo) { NotificationInfo->bUseCopyToClipboard = true; SSourceControlCommon::DisplaySourceControlOperationNotification(NotificationInfo.GetValue(), SNotificationItem::CS_Success); } bCheckinSuccess = true; } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("SCC_Checkin_Failed", "Failed to check in files!"), SNotificationItem::CS_Fail); } }))
2622   Записывает в bSaveDescriptionOnSubmitFailure значение (!bCheckinSuccess && !UserEditChangelistDescription.EqualTo(ChangelistDescriptionToSubmit))
2625 Если (SourceControlWidget->GetResult() == ESubmitResults::SUBMIT_SAVED || bSaveDescriptionOnSubmitFailure)
2627   Объявляет — FChangeListDescription Description;
2628   Вызывает SourceControlWidget->FillChangeListDescription(Description)
2629   Вызывает EditChangelistDescription(Description.Description, ChangelistState)
2632 Если (bCheckinSuccess)
2637   Вызывает SourceControlWidget->ClearChangeListDescription()
```

<a id="sym-1102397"></a>

## SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2489 · function

```
SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4902()
```

Лямбда AST · строки 2489–2489

```
2489 Захват лямбды — []
2489 Вызывает FMessageLog("SourceControl").Open(EMessageSeverity::Warning, true)
```

<a id="sym-1102398"></a>

## SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2506 · function

```
SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4a02()
```

Лямбда AST · строки 2506–2506

```
2506 Захват лямбды — []
2506 Вызывает FMessageLog("SourceControl").Open(EMessageSeverity::Error, true)
```

<a id="sym-1102399"></a>

## SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2602 · function

```
SSourceControlChangelistsWidget::OnSubmitChangelist::__anon377d403c4b02(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2602–2618

```
2601 Захват лямбды — [&SubmitChangelistOperation, &bCheckinSuccess]
2603 Если (InResult == ECommandResult::Succeeded)
2605   Объявляет — TOptional<FNotificationInfo> NotificationInfo = SSourceControlCommon::ConstructSourceControlOperationNotification(SubmitChangelistOperation->GetSuccessMessage());
2606   Если (NotificationInfo)
2608     Записывает в NotificationInfo->bUseCopyToClipboard значение true
2609     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(NotificationInfo.GetValue(), SNotificationItem::CS_Success)
2612   Записывает в bCheckinSuccess значение true
2614 Иначе
2614   Если (InResult == ECommandResult::Failed)
2616     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("SCC_Checkin_Failed", "Failed to check in files!"), SNotificationItem::CS_Fail)
```

<a id="sym-1102400"></a>

## SSourceControlChangelistsWidget::GetCanSubmitChangelistToolTip

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2641 · function

```
FText SSourceControlChangelistsWidget::GetCanSubmitChangelistToolTip() const
```

AST · строки 2641–2649

```
2643 Объявляет — FText Error;
2644 Если (!CanSubmitChangelist(&Error))
2646   Возвращает Error
2648 Возвращает LOCTEXT("SourceControl_SubmitChangeslit_Tooltip", "Submits a changelist")
```

<a id="sym-1102401"></a>

## SSourceControlChangelistsWidget::CanSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2651 · function

```
bool SSourceControlChangelistsWidget::CanSubmitChangelist() const
```

Возвращает результат CanSubmitChangelist с аргументами /*OutFailureMessage*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2651–2654

```
2653 Возвращает CanSubmitChangelist(/*OutFailureMessage*/nullptr)
```

<a id="sym-1102402"></a>

## SSourceControlChangelistsWidget::CanSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2656 · function

```
bool SSourceControlChangelistsWidget::CanSubmitChangelist(FText * OutFailureMessage) const
```

AST · строки 2656–2712

```
2658 Объявляет — FSourceControlChangelistStatePtr Changelist = GetCurrentChangelistState();
2660 Если (Changelist == nullptr)
2662   Если (OutFailureMessage)
2664     Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Submit_Changelist_No_Selection", "No changelist selected.")
2666   Возвращает false
2668 Иначе
2668   Если (Changelist->GetFilesStatesNum() <= 0)
2670     Если (OutFailureMessage)
2672       Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Submit_Changelist_No_Files", "The changelist doesn't contain any files to submit.")
2674     Возвращает false
2676   Иначе
2676     Если (ISourceControlWindowsModule::Get().CanSubmitOverrideDelegate.IsBound())
2679       Объявляет — const FString Identifier = Changelist->GetChangelist()->GetIdentifier();
2681       Объявляет — SSubmitOverrideParameters SubmitOverrideParameters;
2682       Записывает в SubmitOverrideParameters.Description значение Changelist->GetDescriptionText().ToString()
2683       Вызывает SubmitOverrideParameters.ToSubmit.SetSubtype<FString>(Identifier)
2685       Объявляет — FSubmitOverrideReply SubmitOverrideReply = ISourceControlWindowsModule::Get().CanSubmitOverrideDelegate.Execute(SubmitOverrideParameters, OutFailureMessage);
2687       Выбор ветви — switch (SubmitOverrideReply)
2689         Ветка FSubmitOverrideReply::Handled
2690           Возвращает true
2691         Ветка FSubmitOverrideReply::Error
2692           Возвращает false
2695         Ветка FSubmitOverrideReply::ProviderNotSupported
2696         Ветка default
2698           Выходит из ближайшего цикла или switch — break;
2702 Если (Changelist->GetShelvedFilesStatesNum() > 0)
2704   Если (OutFailureMessage)
2706     Записывает в *OutFailureMessage значение LOCTEXT("Cannot_Submit_Changelist_Has_Shelved_Files", "The changelist contains shelved files.")
2708   Возвращает false
2711 Возвращает true
```

<a id="sym-1102403"></a>

## SSourceControlChangelistsWidget::OnValidateChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2714 · function

```
void SSourceControlChangelistsWidget::OnValidateChangelist()
```

AST · строки 2714–2743

```
2716 Объявляет — FSourceControlChangelistStatePtr ChangelistState = GetCurrentChangelistState();
2718 Если (!ChangelistState)
2720   Завершает вызов без значения
2723 Объявляет — FString ChangelistValidationTitle;
2724 Объявляет — FString ChangelistValidationWarningsText;
2725 Объявляет — FString ChangelistValidationErrorsText;
2726 Объявляет — bool bValidationResult = GetChangelistValidationResult(ChangelistState->GetChangelist(), ChangelistValidationTitle, ChangelistValidationWarningsText, ChangelistValidationErrorsText);
2729 Объявляет — FNotificationInfo Info(LOCTEXT("SCC_Validation_Success", "Changelist validated"));
2732 Если (!bValidationResult)
2734   Записывает в Info.Text значение LOCTEXT("SCC_Validation_Failed", "Failed to validate the changelist")
2737 Записывает в Info.ExpireDuration значение 8.0f
2738 Записывает в Info.HyperlinkText значение LOCTEXT("SCC_Validation_ShowLog", "Show Message Log")
2739 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FMessageLog("AssetCheck").Open(EMessageSeverity::Info, true); })
2741 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2742 Вызывает Notification->SetCompletionState(bValidationResult ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-1102404"></a>

## SSourceControlChangelistsWidget::OnValidateChangelist::__anon377d403c4c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2739 · function

```
SSourceControlChangelistsWidget::OnValidateChangelist::__anon377d403c4c02()
```

Лямбда AST · строки 2739–2739

```
2739 Захват лямбды — []
2739 Вызывает FMessageLog("AssetCheck").Open(EMessageSeverity::Info, true)
```

<a id="sym-1102405"></a>

## SSourceControlChangelistsWidget::CanValidateChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2745 · function

```
bool SSourceControlChangelistsWidget::CanValidateChangelist() const
```

AST · строки 2745–2749

```
2747 Объявляет — FSourceControlChangelistStatePtr Changelist = GetCurrentChangelistState();
2748 Возвращает Changelist != nullptr && Changelist->GetFilesStatesNum() > 0
```

<a id="sym-1102406"></a>

## SSourceControlChangelistsWidget::OnNewUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2751 · function

```
void SSourceControlChangelistsWidget::OnNewUncontrolledChangelist()
```

AST · строки 2751–2769

```
2753 Объявляет — FText UncontrolledChangelistDescription;
2754 Объявляет — bool bOk = GetChangelistDescription( nullptr, LOCTEXT("SourceControl.UncontrolledChangelist.New.Title", "New Uncontrolled Changelist..."), LOCTEXT("SourceControl.UncontrolledChangelist.New.Label", "Enter a description for the uncontrolled changelist:"), UncontrolledChangelistDescription);
2760 Если (!bOk)
2762   Завершает вызов без значения
2765 Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Creating_Uncontrolled_Changelist", "Creating uncontrolled changelist..."), [&]() { FUncontrolledChangelistsModule::Get().CreateUncontrolledChangelist(UncontrolledChangelistDescription); })
```

<a id="sym-1102407"></a>

## SSourceControlChangelistsWidget::OnNewUncontrolledChangelist::__anon377d403c4d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2766 · function

```
SSourceControlChangelistsWidget::OnNewUncontrolledChangelist::__anon377d403c4d02()
```

Лямбда AST · строки 2766–2768

```
2765 Захват лямбды — [&]
2767 Вызывает FUncontrolledChangelistsModule::Get().CreateUncontrolledChangelist(UncontrolledChangelistDescription)
```

<a id="sym-1102408"></a>

## SSourceControlChangelistsWidget::OnEditUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2771 · function

```
void SSourceControlChangelistsWidget::OnEditUncontrolledChangelist()
```

AST · строки 2771–2797

```
2773 Объявляет — FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetCurrentUncontrolledChangelistState();
2775 Если (UncontrolledChangelistState == nullptr)
2777   Завершает вызов без значения
2780 Объявляет — FText NewUncontrolledChangelistDescription = UncontrolledChangelistState->GetDisplayText();
2782 Объявляет — bool bOk = GetChangelistDescription( nullptr, LOCTEXT("SourceControl.Uncontrolled.Changelist.New.Title2", "Edit Uncontrolled Changelist..."), LOCTEXT("SourceControl.Uncontrolled.Changelist.New.Label2", "Enter a new description for the uncontrolled changelist:"), NewUncontrolledChangelistDescription);
2788 Если (!bOk)
2790   Завершает вызов без значения
2793 Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Updating_Uncontrolled_Changelist_Description", "Updating uncontrolled changelist description..."), [&NewUncontrolledChangelistDescription, &UncontrolledChangelistState]() { FUncontrolledChangelistsModule::Get().EditUncontrolledChangelist(UncontrolledChangelistState->Changelist, NewUncontrolledChangelistDescription); })
```

<a id="sym-1102409"></a>

## SSourceControlChangelistsWidget::OnEditUncontrolledChangelist::__anon377d403c4e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2794 · function

```
SSourceControlChangelistsWidget::OnEditUncontrolledChangelist::__anon377d403c4e02()
```

Лямбда AST · строки 2794–2796

```
2793 Захват лямбды — [&NewUncontrolledChangelistDescription, &UncontrolledChangelistState]
2795 Вызывает FUncontrolledChangelistsModule::Get().EditUncontrolledChangelist(UncontrolledChangelistState->Changelist, NewUncontrolledChangelistDescription)
```

<a id="sym-1102410"></a>

## SSourceControlChangelistsWidget::CanEditUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2799 · function

```
bool SSourceControlChangelistsWidget::CanEditUncontrolledChangelist()
```

AST · строки 2799–2804

```
2801 Объявляет — FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetCurrentUncontrolledChangelistState();
2803 Возвращает (UncontrolledChangelistState != nullptr) && !UncontrolledChangelistState->Changelist.IsDefault()
```

<a id="sym-1102411"></a>

## SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2806 · function

```
void SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist()
```

AST · строки 2806–2819

```
2808 Объявляет — TOptional<FUncontrolledChangelist> UncontrolledChangelist = GetCurrentUncontrolledChangelist();
2810 Если (!UncontrolledChangelist.IsSet())
2812   Завершает вызов без значения
2815 Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Deleting_Uncontrolled_Changelist", "Deleting uncontrolled changelist..."), [&UncontrolledChangelist]() { FUncontrolledChangelistsModule::Get().DeleteUncontrolledChangelist(UncontrolledChangelist.GetValue()); })
```

<a id="sym-1102412"></a>

## SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist::__anon377d403c4f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2816 · function

```
SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist::__anon377d403c4f02()
```

Лямбда AST · строки 2816–2818

```
2815 Захват лямбды — [&UncontrolledChangelist]
2817 Вызывает FUncontrolledChangelistsModule::Get().DeleteUncontrolledChangelist(UncontrolledChangelist.GetValue())
```

<a id="sym-1102413"></a>

## SSourceControlChangelistsWidget::CanDeleteUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2821 · function

```
bool SSourceControlChangelistsWidget::CanDeleteUncontrolledChangelist()
```

AST · строки 2821–2826

```
2823 Объявляет — FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetCurrentUncontrolledChangelistState();
2825 Возвращает (UncontrolledChangelistState != nullptr) && !UncontrolledChangelistState->Changelist.IsDefault() && !UncontrolledChangelistState->ContainsFiles()
```

<a id="sym-1102414"></a>

## SSourceControlChangelistsWidget::TryMoveFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2828 · function

```
TValueOrError<void,void> SSourceControlChangelistsWidget::TryMoveFiles()
```

AST · строки 2828–3051

```
2830 Объявляет — TArray<FString> SelectedControlledFiles;
2831 Объявляет — TArray<FString> SelectedUncontrolledFiles;
2833 Вызывает GetSelectedFiles(SelectedControlledFiles, SelectedUncontrolledFiles)
2835 Если (SelectedControlledFiles.IsEmpty() && SelectedUncontrolledFiles.IsEmpty())
2837   Возвращает MakeError()
2840 Объявляет — const bool bAddNewChangelistEntry = true;
2841 Объявляет — const bool bAddNewUncontrolledChangelistEntry = AreUncontrolledChangelistsEnabled();
2844 Объявляет — TArray<SSourceControlDescriptionItem> Items;
2845 Вызывает Items.Reset(ChangelistTreeNodes.Num() + UncontrolledChangelistTreeNodes.Num() + (bAddNewChangelistEntry ? 1 : 0))
2847 Если (bAddNewChangelistEntry)
2850   Вызывает Items.Emplace( LOCTEXT("SourceControl_NewChangelistText", "New Changelist"), LOCTEXT("SourceControl_NewChangelistDescription", "<enter description here>"), /*bCanEditDescription=*/true)
2856 Если (bAddNewUncontrolledChangelistEntry)
2859   Вызывает Items.Emplace( LOCTEXT("SourceControl_NewUncontrolledChangelistText", "New Uncontrolled Changelist"), LOCTEXT("SourceControl_NewUncontrolledChangelistDescription", "<enter description here>"), /*bCanEditDescription=*/true)
2865 Объявляет — const bool bCanEditAlreadyExistingChangelistDescription = false;
2867 Перебор — for (TSharedPtr<IChangelistTreeItem>& Changelist : ChangelistTreeNodes)
2869   Если (Changelist->GetTreeItemType() == IChangelistTreeItem::Changelist)
2871     Объявляет — const TSharedPtr<FChangelistTreeItem>& TypedChangelist = StaticCastSharedPtr<FChangelistTreeItem>(Changelist);
2872     Вызывает Items.Emplace(TypedChangelist->GetDisplayText(), TypedChangelist->GetDescriptionText(), bCanEditAlreadyExistingChangelistDescription)
2876 Перебор — for (TSharedPtr<IChangelistTreeItem>& UncontrolledChangelist : UncontrolledChangelistTreeNodes)
2878   Если (UncontrolledChangelist->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
2880     Объявляет — const TSharedPtr<FUncontrolledChangelistTreeItem>& TypedChangelist = StaticCastSharedPtr<FUncontrolledChangelistTreeItem>(UncontrolledChangelist);
2881     Вызывает Items.Emplace(TypedChangelist->GetDisplayText(), FText(), bCanEditAlreadyExistingChangelistDescription)
2885 Объявляет — int32 PickedItem = 0;
2886 Объявляет — FText ChangelistDescription;
2888 Объявляет — bool bOk = PickChangelistOrNewWithDescription( nullptr, LOCTEXT("SourceControl.MoveFiles.Title", "Move Files To..."), LOCTEXT("SourceControl.MoveFIles.Label", "Target Changelist:"), Items, PickedItem, ChangelistDescription);
2896 Если (!bOk)
2898   Возвращает MakeError()
2901 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2903 Объявляет — bool bFailed = false;
2906 Если (bAddNewChangelistEntry && PickedItem == 0)
2909   Объявляет — TSharedRef<FNewChangelist> NewChangelistOperation = ISourceControlOperation::Create<FNewChangelist>();
2910   Вызывает NewChangelistOperation->SetDescription(ChangelistDescription)
2911   Вызывает Execute(LOCTEXT("Moving_Files_New_Changelist", "Moving file(s) to a new changelist..."), NewChangelistOperation, SelectedControlledFiles, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [this, &SelectedUncontrolledFiles, &bFailed](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { // NOTE: Perform uncontrolled move only if the new changelist was created and the controlled file were move. if ((!SelectedUncontrolledFiles.IsEmpty()) && static_cast<FNewChangelist&>(Operation.Get()).GetNewChangelist().IsValid()) { FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(SelectedUncontrolledFiles, static_cast<FNewChangelist&>(Operation.Get()).GetNewChangelist(), SSourceControlCommon::OpenConflictDialog); } SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Changelist_Succeeded", "Files were successfully moved to a new changelist."), SNotificationItem::CS_Success); } if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Changelist_Failed", "Failed to move the file to the new changelist."), SNotificationItem::CS_Fail); bFailed = true; } }))
2931 Иначе
2931   Если ((bAddNewUncontrolledChangelistEntry && bAddNewChangelistEntry && PickedItem == 1) || (bAddNewUncontrolledChangelistEntry && !bAddNewChangelistEntry && PickedItem == 0))
2933     Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Moving_Files_New_Uncontrolled_Changelist", "Moving file(s) to a new uncontrolled changelist..."), [&]() { TArray<FSourceControlStateRef> SelectedControlledFileStates; TArray<FSourceControlStateRef> SelectedUnControlledFileStates; FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get(); GetSelectedFileStates(SelectedControlledFileStates, SelectedUnControlledFileStates); TOptional<FUncontrolledChangelist> NewUncontrolledChangelist = UncontrolledChangelistsModule.CreateUncontrolledChangelist(ChangelistDescription); if (!NewUncontrolledChangelist.IsSet()) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Uncontrolled_Changelist_Failed", "Failed to create a new uncontrolled changelist."), SNotificationItem::CS_Fail); bFailed = true; } else if (!SelectedControlledFileStates.IsEmpty() || !SelectedUnControlledFileStates.IsEmpty()) { UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedControlledFileStates, SelectedUnControlledFileStates, NewUncontrolledChangelist.GetValue()); } // SelectedControlledFiles and/or SelectedUncontrolledFiles can contain UnsavedAssets (IChangelistTreeItem::OfflineFile) else { if (!SelectedControlledFiles.IsEmpty()) { UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedControlledFiles, NewUncontrolledChangelist.GetValue()); } if (!SelectedUncontrolledFiles.IsEmpty()) { UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedUncontrolledFiles, NewUncontrolledChangelist.GetValue()); } } })
2966   Иначе
2969     Объявляет — FChangelistTreeItemPtr MoveDestination;
2970     Объявляет — int32 ChangelistIndex = (bAddNewChangelistEntry ? PickedItem - 1 : PickedItem);
2972     Если (bAddNewUncontrolledChangelistEntry)
2974       Операция — --ChangelistIndex
2975       Вызывает check(ChangelistIndex >= 0)
2978     Если (ChangelistIndex < ChangelistTreeNodes.Num())
2980       Записывает в MoveDestination значение ChangelistTreeNodes[ChangelistIndex]
2982     Иначе
2984       Записывает в MoveDestination значение UncontrolledChangelistTreeNodes[ChangelistIndex - ChangelistTreeNodes.Num()]
2988     Если (MoveDestination->GetTreeItemType() == IChangelistTreeItem::Changelist)
2990       Объявляет — FSourceControlChangelistPtr Changelist = StaticCastSharedPtr<FChangelistTreeItem>(MoveDestination)->ChangelistState->GetChangelist();
2992       Если (!SelectedControlledFiles.IsEmpty())
2994         Вызывает Execute(LOCTEXT("Moving_File_Between_Changelists", "Moving file(s) to the selected changelist..."), ISourceControlOperation::Create<FMoveToChangelist>(), Changelist, SelectedControlledFiles, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda( [&bFailed](const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult) { if (InResult == ECommandResult::Succeeded) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_Between_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success); } else if (InResult == ECommandResult::Failed) { SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_Between_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail); bFailed = true; } }))
3008       Если (!SelectedUncontrolledFiles.IsEmpty())
3010         Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Moving_Uncontrolled_Files_To_Changelist", "Moving uncontrolled files..."), [&]() { FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(SelectedUncontrolledFiles, Changelist, SSourceControlCommon::OpenConflictDialog); })
3016     Иначе
3016       Если (MoveDestination->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
3018         Объявляет — const FUncontrolledChangelist UncontrolledChangelist = StaticCastSharedPtr<FUncontrolledChangelistTreeItem>(MoveDestination)->UncontrolledChangelistState->Changelist;
3020         Объявляет — TArray<FSourceControlStateRef> SelectedControlledFileStates;
3021         Объявляет — TArray<FSourceControlStateRef> SelectedUnControlledFileStates;
3023         Вызывает GetSelectedFileStates(SelectedControlledFileStates, SelectedUnControlledFileStates)
3025         Вызывает ExecuteUncontrolledChangelistOperation(LOCTEXT("Moving_Uncontrolled_Changelist_To", "Moving uncontrolled files..."), [&]() { if ((!SelectedControlledFileStates.IsEmpty()) || (!SelectedUnControlledFileStates.IsEmpty())) { FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedControlledFileStates, SelectedUnControlledFileStates, UncontrolledChangelist); } // SelectedControlledFiles and/or SelectedUncontrolledFiles can contain UnsavedAssets (IChangelistTreeItem::OfflineFile) else { if (!SelectedControlledFiles.IsEmpty()) { FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedControlledFiles, UncontrolledChangelist); } if (!SelectedUncontrolledFiles.IsEmpty()) { FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedUncontrolledFiles, UncontrolledChangelist); } } })
3046 Если (bFailed)
3048   Возвращает MakeError()
3050 Возвращает MakeValue()
```

<a id="sym-1102415"></a>

## SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2913 · function

```
SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5002(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2913–2929

```
2912 Захват лямбды — [this, &SelectedUncontrolledFiles, &bFailed]
2914 Если (InResult == ECommandResult::Succeeded)
2917   Если ((!SelectedUncontrolledFiles.IsEmpty()) && static_cast<FNewChangelist&>(Operation.Get()).GetNewChangelist().IsValid())
2919     Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(SelectedUncontrolledFiles, static_cast<FNewChangelist&>(Operation.Get()).GetNewChangelist(), SSourceControlCommon::OpenConflictDialog)
2922   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Changelist_Succeeded", "Files were successfully moved to a new changelist."), SNotificationItem::CS_Success)
2924 Если (InResult == ECommandResult::Failed)
2926   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Changelist_Failed", "Failed to move the file to the new changelist."), SNotificationItem::CS_Fail)
2927   Записывает в bFailed значение true
```

<a id="sym-1102416"></a>

## SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2934 · function

```
SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5102()
```

Лямбда AST · строки 2934–2964

```
2933 Захват лямбды — [&]
2935 Объявляет — TArray<FSourceControlStateRef> SelectedControlledFileStates;
2936 Объявляет — TArray<FSourceControlStateRef> SelectedUnControlledFileStates;
2937 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get();
2939 Вызывает GetSelectedFileStates(SelectedControlledFileStates, SelectedUnControlledFileStates)
2941 Объявляет — TOptional<FUncontrolledChangelist> NewUncontrolledChangelist = UncontrolledChangelistsModule.CreateUncontrolledChangelist(ChangelistDescription);
2943 Если (!NewUncontrolledChangelist.IsSet())
2945   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_New_Uncontrolled_Changelist_Failed", "Failed to create a new uncontrolled changelist."), SNotificationItem::CS_Fail)
2946   Записывает в bFailed значение true
2948 Иначе
2948   Если (!SelectedControlledFileStates.IsEmpty() || !SelectedUnControlledFileStates.IsEmpty())
2950     Вызывает UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedControlledFileStates, SelectedUnControlledFileStates, NewUncontrolledChangelist.GetValue())
2953   Иначе
2955     Если (!SelectedControlledFiles.IsEmpty())
2957       Вызывает UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedControlledFiles, NewUncontrolledChangelist.GetValue())
2959     Если (!SelectedUncontrolledFiles.IsEmpty())
2961       Вызывает UncontrolledChangelistsModule.MoveFilesToUncontrolledChangelist(SelectedUncontrolledFiles, NewUncontrolledChangelist.GetValue())
```

<a id="sym-1102417"></a>

## SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 2996 · function

```
SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5202(const TSharedRef<ISourceControlOperation>& Operation, ECommandResult::Type InResult)
```

Лямбда AST · строки 2996–3006

```
2995 Захват лямбды — [&bFailed]
2997 Если (InResult == ECommandResult::Succeeded)
2999   Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_Between_Changelist_Succeeded", "File(s) successfully moved to the selected changelist."), SNotificationItem::CS_Success)
3001 Иначе
3001   Если (InResult == ECommandResult::Failed)
3003     Вызывает SSourceControlCommon::DisplaySourceControlOperationNotification(LOCTEXT("Move_Files_Between_Changelist_Failed", "Failed to move the file(s) to the selected changelist."), SNotificationItem::CS_Fail)
3004     Записывает в bFailed значение true
```

<a id="sym-1102418"></a>

## SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3011 · function

```
SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5302()
```

Лямбда AST · строки 3011–3013

```
3010 Захват лямбды — [&]
3012 Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToControlledChangelist(SelectedUncontrolledFiles, Changelist, SSourceControlCommon::OpenConflictDialog)
```

<a id="sym-1102419"></a>

## SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3026 · function

```
SSourceControlChangelistsWidget::TryMoveFiles::__anon377d403c5402()
```

Лямбда AST · строки 3026–3043

```
3025 Захват лямбды — [&]
3027 Если ((!SelectedControlledFileStates.IsEmpty()) || (!SelectedUnControlledFileStates.IsEmpty()))
3029   Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedControlledFileStates, SelectedUnControlledFileStates, UncontrolledChangelist)
3032 Иначе
3034   Если (!SelectedControlledFiles.IsEmpty())
3036     Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedControlledFiles, UncontrolledChangelist)
3038   Если (!SelectedUncontrolledFiles.IsEmpty())
3040     Вызывает FUncontrolledChangelistsModule::Get().MoveFilesToUncontrolledChangelist(SelectedUncontrolledFiles, UncontrolledChangelist)
```

<a id="sym-1102420"></a>

## SSourceControlChangelistsWidget::OnShowHistory

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3053 · function

```
void SSourceControlChangelistsWidget::OnShowHistory()
```

AST · строки 3053–3060

```
3055 Объявляет — TArray<FString> SelectedFiles = GetSelectedFiles();
3056 Если (SelectedFiles.Num() > 0)
3058   Вызывает FSourceControlWindows::DisplayRevisionHistory(SelectedFiles)
```

<a id="sym-1102421"></a>

## SSourceControlChangelistsWidget::OnDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3062 · function

```
void SSourceControlChangelistsWidget::OnDiffAgainstDepot()
```

AST · строки 3062–3069

```
3064 Объявляет — TArray<FString> SelectedFiles = GetSelectedFiles();
3065 Если (SelectedFiles.Num() > 0)
3067   Вызывает FSourceControlWindows::DiffAgainstWorkspace(SelectedFiles[0])
```

<a id="sym-1102422"></a>

## SSourceControlChangelistsWidget::CanDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3071 · function

```
bool SSourceControlChangelistsWidget::CanDiffAgainstDepot()
```

AST · строки 3071–3074

```
3073 Возвращает FileListView->GetNumItemsSelected() == 1 && HasFilesSelected()
```

<a id="sym-1102423"></a>

## SSourceControlChangelistsWidget::OnDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3076 · function

```
void SSourceControlChangelistsWidget::OnDiffAgainstWorkspace()
```

AST · строки 3076–3083

```
3078 Если (GetSelectedShelvedFiles().Num() > 0)
3080   Объявляет — FSourceControlStateRef FileState = StaticCastSharedPtr<FShelvedFileTreeItem>(FileListView->GetSelectedItems()[0])->FileState;
3081   Вызывает FSourceControlWindows::DiffAgainstShelvedFile(FileState)
```

<a id="sym-1102424"></a>

## SSourceControlChangelistsWidget::CanDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3085 · function

```
bool SSourceControlChangelistsWidget::CanDiffAgainstWorkspace()
```

AST · строки 3085–3088

```
3087 Возвращает FileListView->GetNumItemsSelected() == 1 && HasShelvedFilesSelected()
```

<a id="sym-1102425"></a>

## SSourceControlChangelistsWidget::OnSaveAssetsInChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3090 · function

```
void SSourceControlChangelistsWidget::OnSaveAssetsInChangelist()
```

AST · строки 3090–3116

```
3092 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> Files = FileListNodes;
3094 Объявляет — TArray<UPackage*> Packages;
3095 Вызывает Packages.Reserve(Files.Num())
3097 Перебор — for (const TSharedPtr<IChangelistTreeItem>& File : Files)
3099   Если (TSharedPtr<IFileViewTreeItem> FileItem = StaticCastSharedPtr<IFileViewTreeItem>(File); FileItem.IsValid())
3101     Объявляет — FString Filename = FileItem->GetFullPathname();
3102     Объявляет — FString PackageName = UPackageTools::FilenameToPackageName(Filename);
3104     Если (UPackage* Package = FindPackage(nullptr, *PackageName); Package && Package->IsDirty())
3106       Вызывает Packages.Add(Package)
3111 Объявляет — const bool bOnlyDirty = false;
3112 Объявляет — const bool bPromptToSave = false;
3113 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(Packages, bOnlyDirty, bPromptToSave)
3115 Записывает в bShouldRefresh значение true
```

<a id="sym-1102426"></a>

## SSourceControlChangelistsWidget::CanSaveAssetsInChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3118 · function

```
bool SSourceControlChangelistsWidget::CanSaveAssetsInChangelist()
```

AST · строки 3118–3138

```
3120 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> Files = FileListNodes;
3122 Перебор — for (const TSharedPtr<IChangelistTreeItem>& File : Files)
3124   Если (TSharedPtr<IFileViewTreeItem> FileItem = StaticCastSharedPtr<IFileViewTreeItem>(File); FileItem.IsValid())
3126     Объявляет — FString Filename = FileItem->GetFullPathname();
3127     Объявляет — FString PackageName = UPackageTools::FilenameToPackageName(Filename);
3129     Если (UPackage* Package = FindPackage(nullptr, *PackageName); Package && Package->IsDirty())
3131       Возвращает true
3137 Возвращает false
```

<a id="sym-1102427"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3140 · function

```
TSharedPtr<SWidget> SSourceControlChangelistsWidget::OnOpenContextMenu()
```

AST · строки 3140–3471

```
3142 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
3143 Объявляет — static const FName MenuName = "SourceControl.ChangelistContextMenu";
3144 Если (!ToolMenus->IsMenuRegistered(MenuName))
3146   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
3148   Вызывает RegisteredMenu->AddSection("Source Control")
3151 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedChangelistNodes = ChangelistTreeView->GetSelectedItems();
3152 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedUncontrolledChangelistNodes = UncontrolledChangelistTreeView->GetSelectedItems();
3153 Объявляет — TArray<TSharedPtr<IChangelistTreeItem>> SelectedUnsavedAssetNodes = UnsavedAssetsTreeView->GetSelectedItems();
3155 Объявляет — bool bHasSelectedChangelist = SelectedChangelistNodes.Num() > 0 && SelectedChangelistNodes[0]->GetTreeItemType() == IChangelistTreeItem::Changelist;
3156 Объявляет — bool bHasSelectedShelvedChangelistNode = SelectedChangelistNodes.Num() > 0 && SelectedChangelistNodes[0]->GetTreeItemType() == IChangelistTreeItem::ShelvedChangelist;
3157 Объявляет — bool bHasSelectedUncontrolledChangelist = SelectedUncontrolledChangelistNodes.Num() > 0 && SelectedUncontrolledChangelistNodes[0]->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist;
3158 Объявляет — bool bHasSelectedUnsavedAsset = SelectedUnsavedAssetNodes.Num() > 0;
3159 Объявляет — bool bHasSelectedFiles = HasFilesSelected();
3160 Объявляет — bool bHasSelectedShelvedFiles = HasShelvedFilesSelected();
3161 Объявляет — bool bHasEmptySelection = (!bHasSelectedChangelist && !bHasSelectedFiles && !bHasSelectedShelvedFiles);
3164 Объявляет — USourceControlMenuContext* ContextObject = NewObject<USourceControlMenuContext>();
3165 Объявляет — FToolMenuContext Context(ContextObject);
3168 Объявляет — TArray<FString> SelectedControlledFiles;
3169 Объявляет — TArray<FString> SelectedUncontrolledFiles;
3170 Вызывает GetSelectedFiles(SelectedControlledFiles, SelectedUncontrolledFiles)
3171 Вызывает ContextObject->SelectedFiles.Append(SelectedControlledFiles)
3172 Вызывает ContextObject->SelectedFiles.Append(SelectedUncontrolledFiles)
3174 Записывает в ContextObject->SelectedChangelist значение GetChangelistFromSelection()
3176 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
3178 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
3180 Если (bHasSelectedUnsavedAsset)
3182   Вызывает Section.AddMenuEntry( "Save", LOCTEXT("SourceControl_SaveUnsavedAsset", "Save"), FText::FormatOrdered(LOCTEXT("SourceControl_SaveUnsavedAsset_Tooltip", "Save unsaved {0}|plural(one=asset,other=assets)"), ContextObject->SelectedFiles.Num()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FUIAction(FExecuteAction::CreateLambda([this] { TArray<FString> SelectedFiles; GetSelectedFiles(SelectedFiles, SelectedFiles); TArray<UPackage*> Packages; Packages.Reserve(SelectedFiles.Num()); { for (const FString& Filename : SelectedFiles) { FString PackageName = UPackageTools::FilenameToPackageName(Filename); UPackage* Package = FindPackage(nullptr, *PackageName); if (ensure(Package)) { Packages.Add(Package); } else { Packages.Add(UPackageTools::LoadPackage(PackageName)); } } } const bool bOnlyDirty = false; const bool bPromptToSave = false; FEditorFileUtils::PromptForCheckoutAndSave(Packages, bOnlyDirty, bPromptToSave); // Request a changelists refresh in the next tick bShouldRefresh = true; }), FCanExecuteAction::CreateLambda([this] { return HasFilesSelected(); })))
3219   Вызывает Section.AddMenuEntry( "SaveToChangelist", LOCTEXT("SourceControl_SaveUnsavedAssetToChangelist", "Save To Changelist"), FText::FormatOrdered(LOCTEXT("SourceControl_SaveUnsavedAssetToChangelist_Tooltip", "Save {0}|plural(one=this asset,other=these assets) and add {0}|plural(one=it,other=them) to a changelist"), ContextObject->SelectedFiles.Num()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowRight"), FUIAction(FExecuteAction::CreateLambda([this] { FPackageSourceControlHelper PackageHelper; TArray<FString> SelectedFiles; GetSelectedFiles(SelectedFiles, SelectedFiles); TArray<FString> PackageNames; TArray<FString> PackageNamesToCheckout; for (const FString& Filename : SelectedFiles) { FString PackageName = UPackageTools::FilenameToPackageName(Filename); PackageNames.Add(PackageName); // If source control is disabled and the file does not exist then don't try to checkout. if (PackageHelper.UseSourceControl() || IPlatformFile::GetPlatformPhysical().FileExists(*Filename)) { PackageNamesToCheckout.Add(PackageName); } } if (!PackageHelper.Checkout(PackageNamesToCheckout)) { return; } // Actually save the assets TArray<UPackage*> Packages; Packages.Reserve(PackageNames.Num()); { for (const FString& PackageName : PackageNames) { UPackage* Package = FindPackage(nullptr, *PackageName); if (ensure(Package)) { Packages.Add(Package); } else { Packages.Add(UPackageTools::LoadPackage(PackageName)); } } } const bool bOnlyDirty = false; const bool bPromptToSave = false; FEditorFileUtils::PromptForCheckoutAndSave(Packages, bOnlyDirty, bPromptToSave); // Move the files only after saving the packages. // If we are moving files to an uncontrolled changelist, they will be reverted from source control during the move. TryMoveFiles(); // Request a changelists refresh in the next tick bShouldRefresh = true; }), FCanExecuteAction::CreateLambda([this] { return HasFilesSelected(); })))
3282   Вызывает Section.AddSeparator("ActionSeparator")
3286 Если (bHasSelectedChangelist)
3288   Вызывает Section.AddMenuEntry( "SubmitChangelist", LOCTEXT("SourceControl_SubmitChangelist", "Submit Changelist..."), { this, &SSourceControlChangelistsWidget::GetCanSubmitChangelistToolTip }, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnSubmitChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanSubmitChangelist)))
3297   Вызывает Section.AddMenuEntry( "ValidateChangelist", LOCTEXT("SourceControl_ValidateChangelist", "Validate Changelist"), LOCTEXT("SourceControl_ValidateChangeslit_Tooltip", "Validates a changelist"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnValidateChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanValidateChangelist)))
3305   Вызывает Section.AddMenuEntry( "RevertUnchanged", LOCTEXT("SourceControl_RevertUnchanged", "Revert Unchanged"), LOCTEXT("SourceControl_Revert_Unchanged_Tooltip", "Reverts unchanged files & changelists"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnRevertUnchanged), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanRevertUnchanged)))
3315 Если (bHasSelectedChangelist || bHasSelectedUncontrolledChangelist)
3317   Вызывает Section.AddMenuEntry( "Revert", LOCTEXT("SourceControl_Revert", "Revert Files"), LOCTEXT("SourceControl_Revert_Tooltip", "Reverts all files in the changelist or from the selection"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnRevert), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanRevert)))
3327 Если (bHasSelectedChangelist && (bHasSelectedFiles || bHasSelectedShelvedFiles || (bHasSelectedChangelist && (GetCurrentChangelistState()->GetFilesStatesNum() > 0 || GetCurrentChangelistState()->GetShelvedFilesStates().Num() > 0))))
3329   Вызывает Section.AddSeparator("ShelveSeparator")
3332 Если (bHasSelectedChangelist && (bHasSelectedFiles || (bHasSelectedChangelist && GetCurrentChangelistState()->GetFilesStatesNum() > 0)))
3334   Вызывает Section.AddMenuEntry("Shelve", LOCTEXT("SourceControl_Shelve", "Shelve Files"), LOCTEXT("SourceControl_Shelve_Tooltip", "Shelves the changelist or the selected files"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnShelve)))
3341 Если (bHasSelectedShelvedFiles || bHasSelectedShelvedChangelistNode)
3343   Вызывает Section.AddMenuEntry( "Unshelve", LOCTEXT("SourceControl_Unshelve", "Unshelve Files"), LOCTEXT("SourceControl_Unshelve_Tooltip", "Unshelve selected files or changelist"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnUnshelve)))
3350   Вызывает Section.AddMenuEntry( "DeleteShelved", LOCTEXT("SourceControl_DeleteShelved", "Delete Shelved Files"), LOCTEXT("SourceControl_DeleteShelved_Tooltip", "Delete selected shelved files or all from changelist"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnDeleteShelvedFiles)))
3359 Если (bHasSelectedShelvedFiles)
3362   Вызывает Section.AddMenuEntry( "DiffAgainstWorkspace", LOCTEXT("SourceControl_DiffAgainstWorkspace", "Diff Against Workspace Files..."), LOCTEXT("SourceControl_DiffAgainstWorkspace_Tooltip", "Diff shelved file against the (local) workspace file"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnDiffAgainstWorkspace), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanDiffAgainstWorkspace)))
3372 Если (bHasEmptySelection || bHasSelectedChangelist)
3374   Вызывает Section.AddSeparator("ChangelistsSeparator")
3377 Если (bHasSelectedChangelist)
3379   Вызывает Section.AddMenuEntry( "EditChangelist", LOCTEXT("SourceControl_EditChangelist", "Edit Changelist..."), LOCTEXT("SourceControl_Edit_Changelist_Tooltip", "Edit a changelist description"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnEditChangelist)))
3386   Вызывает Section.AddMenuEntry( "DeleteChangelist", LOCTEXT("SourceControl_DeleteChangelist", "Delete Empty Changelist"), LOCTEXT("SourceControl_Delete_Changelist_Tooltip", "Deletes an empty changelist"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnDeleteChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanDeleteChangelist)))
3396 Если (bHasSelectedUncontrolledChangelist)
3398   Вызывает Section.AddMenuEntry( "EditUncontrolledChangelist", LOCTEXT("SourceControl_EditUncontrolledChangelist", "Edit Uncontrolled Changelist..."), LOCTEXT("SourceControl_Edit_Uncontrolled_Changelist_Tooltip", "Edit an uncontrolled changelist description"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnEditUncontrolledChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanEditUncontrolledChangelist)))
3407   Вызывает Section.AddMenuEntry( "DeleteUncontrolledChangelist", LOCTEXT("SourceControl_DeleteUncontrolledChangelist", "Delete Empty Changelist"), LOCTEXT("SourceControl_Delete_Uncontrolled_Changelist_Tooltip", "Deletes an empty uncontrolled changelist"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanDeleteUncontrolledChangelist)))
3418 Если (bHasSelectedFiles && !bHasSelectedUnsavedAsset)
3420   Вызывает Section.AddSeparator("FilesSeparator")
3422   Вызывает Section.AddMenuEntry( "MoveFiles", LOCTEXT("SourceControl_MoveFiles", "Move Files To..."), LOCTEXT("SourceControl_MoveFiles_Tooltip", "Move Files To A Different Changelist..."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { TryMoveFiles(); })))
3428   Вызывает Section.AddMenuEntry( "ShowHistory", LOCTEXT("SourceControl_ShowHistory", "Show History..."), LOCTEXT("SourceControl_ShowHistory_ToolTip", "Show File History From Selection..."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnShowHistory)))
3435   Вызывает Section.AddMenuEntry( "DiffAgainstLocalVersion", LOCTEXT("SourceControl_DiffAgainstDepot", "Diff Against Depot..."), LOCTEXT("SourceControl_DiffAgainstLocal_Tooltip", "Diff local file against depot revision."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnDiffAgainstDepot), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanDiffAgainstDepot)))
3445 Если (FUncontrolledChangelistsModule::Get().IsEnabled() && !bHasSelectedUnsavedAsset)
3447   Вызывает Section.AddSeparator("ReconcileSeparator")
3449   Вызывает Section.AddMenuEntry( "Reconcile assets", LOCTEXT("SourceControl_ReconcileAssets", "Reconcile assets"), LOCTEXT("SourceControl_ReconcileAssets_Tooltip", "Look for uncontrolled modification in currently added assets."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { FUncontrolledChangelistsModule::Get().OnReconcileAssets(); })))
3457 Если (bHasSelectedChangelist || bHasSelectedUncontrolledChangelist)
3459   Вызывает Section.AddSeparator("SaveAssets")
3461   Вызывает Section.AddMenuEntry( "Save assets", LOCTEXT("SourceControl_SaveAssets", "Save All"), LOCTEXT("SourceControl_SaveAssets_Tooltip", "Save all unsaved assets in the selected changelist."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::OnSaveAssetsInChangelist), FCanExecuteAction::CreateSP(this, &SSourceControlChangelistsWidget::CanSaveAssetsInChangelist)))
3470 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-1102428"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3187 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5502
```

Лямбда AST · строки 3187–3214

```
3186 Захват лямбды — [this]
3188 Объявляет — TArray<FString> SelectedFiles;
3189 Вызывает GetSelectedFiles(SelectedFiles, SelectedFiles)
3190 Объявляет — TArray<UPackage*> Packages;
3191 Вызывает Packages.Reserve(SelectedFiles.Num())
3193 Перебор — for (const FString& Filename : SelectedFiles)
3195   Объявляет — FString PackageName = UPackageTools::FilenameToPackageName(Filename);
3196   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
3197   Если (ensure(Package))
3199     Вызывает Packages.Add(Package)
3201   Иначе
3203     Вызывает Packages.Add(UPackageTools::LoadPackage(PackageName))
3207 Объявляет — const bool bOnlyDirty = false;
3208 Объявляет — const bool bPromptToSave = false;
3209 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(Packages, bOnlyDirty, bPromptToSave)
3212 Записывает в bShouldRefresh значение true
```

<a id="sym-1102429"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3215 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5602
```

Лямбда AST · строки 3215–3217

```
3214 Захват лямбды — [this]
3216 Возвращает HasFilesSelected()
```

<a id="sym-1102430"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3224 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5702
```

Лямбда AST · строки 3224–3277

```
3223 Захват лямбды — [this]
3225 Объявляет — FPackageSourceControlHelper PackageHelper;
3227 Объявляет — TArray<FString> SelectedFiles;
3228 Вызывает GetSelectedFiles(SelectedFiles, SelectedFiles)
3230 Объявляет — TArray<FString> PackageNames;
3231 Объявляет — TArray<FString> PackageNamesToCheckout;
3232 Перебор — for (const FString& Filename : SelectedFiles)
3234   Объявляет — FString PackageName = UPackageTools::FilenameToPackageName(Filename);
3235   Вызывает PackageNames.Add(PackageName)
3238   Если (PackageHelper.UseSourceControl() || IPlatformFile::GetPlatformPhysical().FileExists(*Filename))
3240     Вызывает PackageNamesToCheckout.Add(PackageName)
3244 Если (!PackageHelper.Checkout(PackageNamesToCheckout))
3246   Завершает вызов без значения
3250 Объявляет — TArray<UPackage*> Packages;
3251 Вызывает Packages.Reserve(PackageNames.Num())
3253 Перебор — for (const FString& PackageName : PackageNames)
3255   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
3256   Если (ensure(Package))
3258     Вызывает Packages.Add(Package)
3260   Иначе
3262     Вызывает Packages.Add(UPackageTools::LoadPackage(PackageName))
3266 Объявляет — const bool bOnlyDirty = false;
3267 Объявляет — const bool bPromptToSave = false;
3268 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(Packages, bOnlyDirty, bPromptToSave)
3272 Вызывает TryMoveFiles()
3275 Записывает в bShouldRefresh значение true
```

<a id="sym-1102431"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3278 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5802
```

Лямбда AST · строки 3278–3280

```
3277 Захват лямбды — [this]
3279 Возвращает HasFilesSelected()
```

<a id="sym-1102432"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3426 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5902
```

Лямбда AST · строки 3426–3426

```
3426 Захват лямбды — [this]
3426 Вызывает TryMoveFiles()
```

<a id="sym-1102433"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3454 · function

```
SSourceControlChangelistsWidget::OnOpenContextMenu::__anon377d403c5a02()
```

Лямбда AST · строки 3454–3454

```
3454 Захват лямбды — []
3454 Вызывает FUncontrolledChangelistsModule::Get().OnReconcileAssets()
```

<a id="sym-1102434"></a>

## SSourceControlChangelistsWidget::CreateChangelistTreeView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3473 · function

```
TSharedRef<STreeView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateChangelistTreeView(TArray<TSharedPtr<IChangelistTreeItem>> & ItemSources)
```

AST · строки 3473–3483

```
3475 Возвращает SNew(STreeView<FChangelistTreeItemPtr>) .TreeItemsSource(&ItemSources) .OnGenerateRow(this, &SSourceControlChangelistsWidget::OnGenerateRow) .OnGetChildren(this, &SSourceControlChangelistsWidget::OnGetChangelistChildren) .SelectionMode(ESelectionMode::Single) .OnMouseButtonDoubleClick(this, &SSourceControlChangelistsWidget::OnItemDoubleClicked) .OnContextMenuOpening(this, &SSourceControlChangelistsWidget::OnOpenContextMenu) .OnSelectionChanged(this, &SSourceControlChangelistsWidget::OnChangelistSelectionChanged)
```

<a id="sym-1102435"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3485 · function

```
TSharedRef<SListView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateChangelistFilesView()
```

AST · строки 3485–3615

```
3487 Объявляет — USourceControlSettings* Settings = GetMutableDefault<USourceControlSettings>();
3488 Если (!Settings->bShowAssetTypeColumn)
3490   Вызывает FileViewHiddenColumnsList.Add(SourceControlFileViewColumn::Type::Id())
3492 Если (!Settings->bShowAssetLastModifiedTimeColumn)
3494   Вызывает FileViewHiddenColumnsList.Add(SourceControlFileViewColumn::LastModifiedTimestamp::Id())
3496 Если (!Settings->bShowAssetCheckedOutByColumn)
3498   Вызывает FileViewHiddenColumnsList.Add(SourceControlFileViewColumn::CheckedOutByUser::Id())
3501 Объявляет — TSharedRef<SListView<FChangelistTreeItemPtr>> FileView = SNew(SListView<FChangelistTreeItemPtr>) .ListItemsSource(&FileListNodes) .OnGenerateRow(this, &SSourceControlChangelistsWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SSourceControlChangelistsWidget::OnOpenContextMenu) .OnMouseButtonDoubleClick(this, &SSourceControlChangelistsWidget::OnItemDoubleClicked) .OnListViewScrolled_Lambda([this](double InScrollOffset) { if (!IsFileViewSortedByFileStatusIcon()) { bUpdateMonitoredFileStatusList = true; } }) // If sorted by status icon, the full list of file is already monitored. .OnItemToString_Debug_Lambda([this](FChangelistTreeItemPtr Item) { return static_cast<IFileViewTreeItem*>(Item.Get())->GetName(); }) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(FileViewHiddenColumnsList) .OnHiddenColumnsListChanged(this, &SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Icon::Id()) .DefaultLabel(SourceControlFileViewColumn::Icon::GetDisplayText()) // Displayed in the drop down menu to show/hide columns .DefaultTooltip(SourceControlFileViewColumn::Icon::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillSized(18) .HeaderContentPadding(FMargin(0)) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Icon::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Icon::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this](){ return GetColumnSortMode(SourceControlFileViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.ChangelistsTab")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] +SHeaderRow::Column(SourceControlFileViewColumn::Shelve::Id()) .DefaultLabel(SourceControlFileViewColumn::Shelve::GetDisplayText()) // Displayed in the drop down menu to show/hide columns .DefaultTooltip(SourceControlFileViewColumn::Shelve::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillSized(18) .HeaderContentPadding(FMargin(0)) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Shelve::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Shelve::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this](){ return GetColumnSortMode(SourceControlFileViewColumn::Shelve::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Shelved")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] +SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(SourceControlFileViewColumn::Name::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(1.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Name::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(SourceControlFileViewColumn::Path::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(3.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Path::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .FillWidth(2.0f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Type::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::LastModifiedTimestamp::Id()) .DefaultLabel(SourceControlFileViewColumn::LastModifiedTimestamp::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::LastModifiedTimestamp::GetToolTipText()) .FillWidth(1.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::LastModifiedTimestamp::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::LastModifiedTimestamp::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::CheckedOutByUser::Id()) .DefaultLabel(SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText()) .FillWidth(1.0f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::CheckedOutByUser::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::CheckedOutByUser::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged));
3614 Возвращает FileView
```

<a id="sym-1102436"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3507 · function

```
SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5b02(double InScrollOffset)
```

Лямбда AST · строки 3507–3507

```
3507 Захват лямбды — [this]
3507 Если (!IsFileViewSortedByFileStatusIcon())
3507   Записывает в bUpdateMonitoredFileStatusList значение true
```

<a id="sym-1102437"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5c02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3508 · function

```
SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5c02(FChangelistTreeItemPtr Item)
```

Лямбда AST · строки 3508–3508

```
3508 Захват лямбды — [this]
3508 Возвращает static_cast<IFileViewTreeItem*>(Item.Get())->GetName()
```

<a id="sym-1102438"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5d02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3535 · function

```
SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5d02()
```

Лямбда AST · строки 3535–3535

```
3535 Захват лямбды — [this]
3535 Возвращает GetColumnSortMode(SourceControlFileViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102439"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5e02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3563 · function

```
SSourceControlChangelistsWidget::CreateChangelistFilesView::__anon377d403c5e02()
```

Лямбда AST · строки 3563–3563

```
3563 Захват лямбды — [this]
3563 Возвращает GetColumnSortMode(SourceControlFileViewColumn::Shelve::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102440"></a>

## SSourceControlChangelistsWidget::CreateUnsavedAssetsFilesView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3617 · function

```
TSharedRef<SListView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateUnsavedAssetsFilesView()
```

AST · строки 3617–3671

```
3619 Объявляет — TSharedRef<SListView<FChangelistTreeItemPtr>> FileView = SNew(SListView<FChangelistTreeItemPtr>) .ListItemsSource(&FileListNodes) .OnGenerateRow(this, &SSourceControlChangelistsWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SSourceControlChangelistsWidget::OnOpenContextMenu) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(FileViewHiddenColumnsList) .OnHiddenColumnsListChanged(this, &SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(SourceControlFileViewColumn::Name::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(1.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Name::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(SourceControlFileViewColumn::Path::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(3.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Path::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(3.5f) .SortPriority(this, &SSourceControlChangelistsWidget::GetColumnSortPriority, SourceControlFileViewColumn::Type::Id()) .SortMode(this, &SSourceControlChangelistsWidget::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlChangelistsWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Discard::Id()) .DefaultLabel(SourceControlFileViewColumn::Discard::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Discard::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FixedWidth(18) .HeaderContentPadding(FMargin(0)) .HAlignHeader(HAlign_Right) [ SNew(SBox) .WidthOverride(18) .HeightOverride(16) ]);
3670 Возвращает FileView
```

<a id="sym-1102441"></a>

## SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3673 · function

```
void SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged()
```

AST · строки 3673–3699

```
3675 Если (FileListView && FileListView->GetHeaderRow())
3677   Объявляет — USourceControlSettings* Settings = GetMutableDefault<USourceControlSettings>();
3678   Записывает в Settings->bShowAssetTypeColumn значение true
3679   Записывает в Settings->bShowAssetCheckedOutByColumn значение true
3680   Записывает в Settings->bShowAssetLastModifiedTimeColumn значение true
3682   Перебор — for (const FName& ColumnId : FileListView->GetHeaderRow()->GetHiddenColumnIds())
3684     Если (ColumnId == SourceControlFileViewColumn::Type::Id())
3686       Записывает в Settings->bShowAssetTypeColumn значение false
3688     Иначе
3688       Если (ColumnId == SourceControlFileViewColumn::LastModifiedTimestamp::Id())
3690         Записывает в Settings->bShowAssetLastModifiedTimeColumn значение false
3692       Иначе
3692         Если (ColumnId == SourceControlFileViewColumn::CheckedOutByUser::Id())
3694           Записывает в Settings->bShowAssetCheckedOutByColumn значение false
3697   Вызывает Settings->SaveConfig()
```

<a id="sym-1102442"></a>

## SSourceControlChangelistsWidget::OnGenerateRow

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3701 · function

```
TSharedRef<ITableRow> SSourceControlChangelistsWidget::OnGenerateRow(TSharedPtr<IChangelistTreeItem> InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 3701–3753

```
3703 Выбор ветви — switch (InTreeItem->GetTreeItemType())
3705   Ветка IChangelistTreeItem::Changelist
3706     Возвращает SNew(SChangelistTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return ChangelistExpandableArea->GetSearchedText(); }) .OnPostDrop_Lambda([this] { OnRefreshUI(ERefreshFlags::All); })
3711   Ветка IChangelistTreeItem::UncontrolledChangelist
3712     Возвращает SNew(SUncontrolledChangelistTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return UncontrolledChangelistExpandableArea->GetSearchedText(); }) .OnPostDrop_Lambda([this] { OnRefreshUI(ERefreshFlags::All); })
3717   Ветка IChangelistTreeItem::File
3718     Записывает в bUpdateMonitoredFileStatusList значение true
3719     Возвращает SNew(SFileTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return FileSearchBox->GetText(); }) .PathFlags_Lambda([this]() { return bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default; }) .OnDragDetected(this, &SSourceControlChangelistsWidget::OnFilesDragged)
3725   Ветка IChangelistTreeItem::OfflineFile
3726     Записывает в bUpdateMonitoredFileStatusList значение true
3727     Возвращает SNew(SOfflineFileTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return FileSearchBox->GetText(); }) .PathFlags_Lambda([this]() { return bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default; }) .OnDragDetected(this, &SSourceControlChangelistsWidget::OnUnsavedAssetsDragged)
3733   Ветка IChangelistTreeItem::ShelvedChangelist
3734     Возвращает SNew(SShelvedFilesTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return ChangelistExpandableArea->GetSearchedText(); })
3738   Ветка IChangelistTreeItem::ShelvedFile
3739     Записывает в bUpdateMonitoredFileStatusList значение true
3740     Возвращает SNew(SFileTableRow, OwnerTable) .TreeItemToVisualize(InTreeItem) .HighlightText_Lambda([this]() { return FileSearchBox->GetText(); }) .PathFlags_Lambda([this]() { return bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default; })
3745   Ветка IChangelistTreeItem::UnsavedAssets
3746     Возвращает SNew(SUnsavedAssetsTableRow, OwnerTable)
3748   Ветка default
3749     Вызывает checkNoEntry()
3750 Операция — ;
3752 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable)
```

<a id="sym-1102443"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c5f02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3708 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c5f02()
```

Лямбда AST · строки 3708–3708

```
3708 Захват лямбды — [this]
3708 Возвращает ChangelistExpandableArea->GetSearchedText()
```

<a id="sym-1102444"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6002

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3709 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6002
```

Лямбда AST · строки 3709–3709

```
3709 Захват лямбды — [this]
3709 Вызывает OnRefreshUI(ERefreshFlags::All)
```

<a id="sym-1102445"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6102

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3714 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6102()
```

Лямбда AST · строки 3714–3714

```
3714 Захват лямбды — [this]
3714 Возвращает UncontrolledChangelistExpandableArea->GetSearchedText()
```

<a id="sym-1102446"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6202

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3715 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6202
```

Лямбда AST · строки 3715–3715

```
3715 Захват лямбды — [this]
3715 Вызывает OnRefreshUI(ERefreshFlags::All)
```

<a id="sym-1102447"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6302

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3721 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6302()
```

Лямбда AST · строки 3721–3721

```
3721 Захват лямбды — [this]
3721 Возвращает FileSearchBox->GetText()
```

<a id="sym-1102448"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6402

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3722 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6402()
```

Лямбда AST · строки 3722–3722

```
3722 Захват лямбды — [this]
3722 Возвращает bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default
```

<a id="sym-1102449"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6502

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3729 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6502()
```

Лямбда AST · строки 3729–3729

```
3729 Захват лямбды — [this]
3729 Возвращает FileSearchBox->GetText()
```

<a id="sym-1102450"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6602

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3730 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6602()
```

Лямбда AST · строки 3730–3730

```
3730 Захват лямбды — [this]
3730 Возвращает bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default
```

<a id="sym-1102451"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6702

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3736 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6702()
```

Лямбда AST · строки 3736–3736

```
3736 Захват лямбды — [this]
3736 Возвращает ChangelistExpandableArea->GetSearchedText()
```

<a id="sym-1102452"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6802

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3742 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6802()
```

Лямбда AST · строки 3742–3742

```
3742 Захват лямбды — [this]
3742 Возвращает FileSearchBox->GetText()
```

<a id="sym-1102453"></a>

## SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6902

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3743 · function

```
SSourceControlChangelistsWidget::OnGenerateRow::__anon377d403c6902()
```

Лямбда AST · строки 3743–3743

```
3743 Захват лямбды — [this]
3743 Возвращает bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default
```

<a id="sym-1102454"></a>

## SSourceControlChangelistsWidget::OnFilesDragged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3755 · function

```
FReply SSourceControlChangelistsWidget::OnFilesDragged(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 3755–3785

```
3757 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && !FileListView->GetSelectedItems().IsEmpty())
3759   Объявляет — TSharedRef<FSCCFileDragDropOp> Operation = MakeShared<FSCCFileDragDropOp>();
3761   Перебор — for (const FChangelistTreeItemPtr& InTreeItem : FileListView->GetSelectedItems())
3763     Если (InTreeItem->GetTreeItemType() == IChangelistTreeItem::File)
3765       Объявляет — TSharedRef<FFileTreeItem> FileTreeItem = StaticCastSharedRef<FFileTreeItem>(InTreeItem.ToSharedRef());
3766       Объявляет — FSourceControlStateRef FileState = FileTreeItem->FileState;
3768       Если (FileTreeItem->GetParent()->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
3770         Вызывает Operation->UncontrolledFiles.Add(MoveTemp(FileState))
3772       Иначе
3774         Вызывает Operation->Files.Add(MoveTemp(FileState))
3779   Вызывает Operation->Construct()
3781   Возвращает FReply::Handled().BeginDragDrop(Operation)
3784 Возвращает FReply::Unhandled()
```

<a id="sym-1102455"></a>

## SSourceControlChangelistsWidget::OnUnsavedAssetsDragged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3787 · function

```
FReply SSourceControlChangelistsWidget::OnUnsavedAssetsDragged(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 3787–3809

```
3789 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && !UnsavedAssetsFileListView->GetSelectedItems().IsEmpty())
3791   Объявляет — TSharedRef<FSCCFileDragDropOp> Operation = MakeShared<FSCCFileDragDropOp>();
3793   Перебор — for (const FChangelistTreeItemPtr& InTreeItem : UnsavedAssetsFileListView->GetSelectedItems())
3795     Если (InTreeItem->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
3797       Объявляет — TSharedRef<FOfflineFileTreeItem> FileTreeItem = StaticCastSharedRef<FOfflineFileTreeItem>(InTreeItem.ToSharedRef());
3798       Вызывает Operation->OfflineFiles.Emplace(FileTreeItem->GetFullPathname())
3802   Вызывает Operation->Construct()
3805   Возвращает FReply::Handled().BeginDragDrop(Operation)
3808 Возвращает FReply::Unhandled()
```

<a id="sym-1102456"></a>

## SSourceControlChangelistsWidget::OnGetChangelistChildren

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3811 · function

```
void SSourceControlChangelistsWidget::OnGetChangelistChildren(FChangelistTreeItemPtr InParent,TArray<FChangelistTreeItemPtr> & OutChildren)
```

AST · строки 3811–3829

```
3813 Если (InParent->GetTreeItemType() == IChangelistTreeItem::Changelist)
3815   Объявляет — const FChangelistTreeItem* ChangelistItem = static_cast<const FChangelistTreeItem*>(InParent.Get());
3816   Если (ChangelistItem->GetShelvedFileCount() > 0 && ChangelistItem->ShelvedChangelistItem->GetParent() != nullptr)
3818     Вызывает OutChildren.Add(ChangelistItem->ShelvedChangelistItem)
3821 Иначе
3821   Если (InParent->GetTreeItemType() == IChangelistTreeItem::UncontrolledChangelist)
3825   Иначе
3825     Если (InParent->GetTreeItemType() == IChangelistTreeItem::UnsavedAssets)
```

<a id="sym-1102457"></a>

## SSourceControlChangelistsWidget::OnItemDoubleClicked

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3831 · function

```
void SSourceControlChangelistsWidget::OnItemDoubleClicked(TSharedPtr<IChangelistTreeItem> Item)
```

AST · строки 3831–3851

```
3833 Если (Item->GetTreeItemType() == IChangelistTreeItem::File || Item->GetTreeItemType() == IChangelistTreeItem::OfflineFile)
3835   Объявляет — const FString& Filename = StaticCastSharedPtr<IFileViewTreeItem>(Item)->GetFullPathname();
3836   Вызывает ISourceControlWindowsModule::Get().OnChangelistFileDoubleClicked().Broadcast(Filename)
3838 Иначе
3838   Если (Item->GetTreeItemType() == IChangelistTreeItem::Changelist)
3841     Объявляет — FText FailureMessage;
3842     Если (CanSubmitChangelist(&FailureMessage))
3844       Вызывает OnSubmitChangelist()
3846     Иначе
3848       Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, FailureMessage, LOCTEXT("Cannot_Submit_Changelist_Title", "Cannot Submit Changelist"))
```

<a id="sym-1102458"></a>

## SSourceControlChangelistsWidget::OnChangelistSelectionChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3853 · function

```
void SSourceControlChangelistsWidget::OnChangelistSelectionChanged(TSharedPtr<IChangelistTreeItem> SelectedChangelist,ESelectInfo::Type SelectionType)
```

AST · строки 3853–3893

```
3855 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::OnChangelistSelectionChanged)
3857 Вызывает FileListNodes.Reset()
3858 Вызывает GetActiveFileListView().RequestListRefresh()
3860 Записывает в bUpdateMonitoredFileStatusList значение true
3862 Если (SelectedChangelist)
3864   Объявляет — IChangelistTreeItem::TreeItemType ChangelistType = SelectedChangelist->GetTreeItemType();
3865   Выбор ветви — switch (ChangelistType)
3867     Ветка IChangelistTreeItem::Changelist
3868     Ветка IChangelistTreeItem::ShelvedChangelist
3869       Вызывает UncontrolledChangelistTreeView->ClearSelection()
3870       Вызывает UnsavedAssetsTreeView->ClearSelection()
3871       Вызывает FileListViewSwitcher->SetActiveWidget(FileListView.ToSharedRef())
3872       Вызывает OnRefreshUI(ERefreshFlags::SourceControlChangelists)
3873       Выходит из ближайшего цикла или switch — break;
3875     Ветка IChangelistTreeItem::UncontrolledChangelist
3876       Вызывает ChangelistTreeView->ClearSelection()
3877       Вызывает UnsavedAssetsTreeView->ClearSelection()
3878       Вызывает FileListViewSwitcher->SetActiveWidget(FileListView.ToSharedRef())
3879       Вызывает OnRefreshUI(ERefreshFlags::UncontrolledChangelists)
3880       Выходит из ближайшего цикла или switch — break;
3882     Ветка IChangelistTreeItem::UnsavedAssets
3883       Вызывает ChangelistTreeView->ClearSelection()
3884       Вызывает UncontrolledChangelistTreeView->ClearSelection()
3885       Вызывает FileListViewSwitcher->SetActiveWidget(UnsavedAssetsFileListView.ToSharedRef())
3886       Вызывает OnRefreshUI(ERefreshFlags::UnsavedAssets)
3887       Выходит из ближайшего цикла или switch — break;
3889     Ветка default
3890       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1102459"></a>

## SSourceControlChangelistsWidget::GetColumnSortPriority

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3895 · function

```
EColumnSortPriority::Type SSourceControlChangelistsWidget::GetColumnSortPriority(const FName ColumnId) const
```

AST · строки 3895–3907

```
3897 Если (ColumnId == PrimarySortedColumn)
3899   Возвращает EColumnSortPriority::Primary
3901 Иначе
3901   Если (ColumnId == SecondarySortedColumn)
3903     Возвращает EColumnSortPriority::Secondary
3906 Возвращает EColumnSortPriority::Max
```

<a id="sym-1102460"></a>

## SSourceControlChangelistsWidget::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3909 · function

```
EColumnSortMode::Type SSourceControlChangelistsWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 3909–3921

```
3911 Если (ColumnId == PrimarySortedColumn)
3913   Возвращает PrimarySortMode
3915 Иначе
3915   Если (ColumnId == SecondarySortedColumn)
3917     Возвращает SecondarySortMode
3920 Возвращает EColumnSortMode::None
```

<a id="sym-1102461"></a>

## SSourceControlChangelistsWidget::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3923 · function

```
void SSourceControlChangelistsWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 3923–3949

```
3925 Если (InSortPriority == EColumnSortPriority::Primary)
3927   Записывает в PrimarySortedColumn значение InColumnId
3928   Записывает в PrimarySortMode значение InSortMode
3930   Если (InColumnId == SecondarySortedColumn)
3932     Записывает в SecondarySortedColumn значение FName()
3933     Записывает в SecondarySortMode значение EColumnSortMode::None
3936 Иначе
3936   Если (InSortPriority == EColumnSortPriority::Secondary)
3938     Записывает в SecondarySortedColumn значение InColumnId
3939     Записывает в SecondarySortMode значение InSortMode
3942 Если (IsFileViewSortedByFileStatusIcon() || IsFileViewSortedByFileShelveIcon())
3944   Записывает в bUpdateMonitoredFileStatusList значение true
3947 Вызывает SortFileView()
3948 Вызывает GetActiveFileListView().RequestListRefresh()
```

<a id="sym-1102462"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByFileStatusIcon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3951 · function

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByFileStatusIcon() const
```

AST · строки 3951–3954

```
3953 Возвращает PrimarySortedColumn == SourceControlFileViewColumn::Icon::Id() || SecondarySortedColumn == SourceControlFileViewColumn::Icon::Id()
```

<a id="sym-1102463"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByFileShelveIcon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3956 · function

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByFileShelveIcon() const
```

AST · строки 3956–3959

```
3958 Возвращает PrimarySortedColumn == SourceControlFileViewColumn::Shelve::Id() || SecondarySortedColumn == SourceControlFileViewColumn::Shelve::Id()
```

<a id="sym-1102464"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3961 · function

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByLastModifiedTimestamp() const
```

AST · строки 3961–3964

```
3963 Возвращает PrimarySortedColumn == SourceControlFileViewColumn::LastModifiedTimestamp::Id() || SecondarySortedColumn == SourceControlFileViewColumn::LastModifiedTimestamp::Id()
```

<a id="sym-1102465"></a>

## SSourceControlChangelistsWidget::SortFileView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3966 · function

```
void SSourceControlChangelistsWidget::SortFileView()
```

AST · строки 3966–4034

```
3968 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSourceControlChangelistsWidget::SortFileView)
3970 Если (PrimarySortedColumn.IsNone() || FileListNodes.IsEmpty())
3972   Завершает вызов без значения
3975 Объявляет — const SourceControlFileViewColumn::EPathFlags PathFlags = bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default;
3978 Объявляет — TFunction<int32(const IFileViewTreeItem&, const IFileViewTreeItem&)> PrimaryCompare = SourceControlFileViewColumn::GetColumnComparer(PrimarySortedColumn, PathFlags);
3979 Объявляет — TFunction<int32(const IFileViewTreeItem&, const IFileViewTreeItem&)> SecondaryCompare;
3980 Если (!SecondarySortedColumn.IsNone())
3982   Записывает в SecondaryCompare значение SourceControlFileViewColumn::GetColumnComparer(SecondarySortedColumn, PathFlags)
3985 Если (PrimarySortMode == EColumnSortMode::Ascending)
3990   Вызывает FileListNodes.Sort([this, &PrimaryCompare, &SecondaryCompare](const TSharedPtr<IChangelistTreeItem>& Lhs, const TSharedPtr<IChangelistTreeItem>& Rhs) { int32 Result = PrimaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)); if (Result < 0) { return true; } else if (Result > 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) < 0; } else { return SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) > 0; } })
4011 Иначе
4013   Вызывает FileListNodes.Sort([this, &PrimaryCompare, &SecondaryCompare](const TSharedPtr<IChangelistTreeItem>& Lhs, const TSharedPtr<IChangelistTreeItem>& Rhs) { int32 Result = PrimaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)); if (Result > 0) { return true; } else if (Result < 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) < 0; } else { return SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) > 0; } })
```

<a id="sym-1102466"></a>

## SSourceControlChangelistsWidget::SortFileView::__anon377d403c6a02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 3991 · function

```
SSourceControlChangelistsWidget::SortFileView::__anon377d403c6a02(const TSharedPtr<IChangelistTreeItem>& Lhs, const TSharedPtr<IChangelistTreeItem>& Rhs)
```

Лямбда AST · строки 3991–4009

```
3990 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
3992 Объявляет — int32 Result = PrimaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs));
3993 Если (Result < 0)
3995   Возвращает true
3997 Иначе
3997   Если (Result > 0 || !SecondaryCompare)
3999     Возвращает false
4001   Иначе
4001     Если (SecondarySortMode == EColumnSortMode::Ascending)
4003       Возвращает SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) < 0
4005     Иначе
4007       Возвращает SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) > 0
```

<a id="sym-1102467"></a>

## SSourceControlChangelistsWidget::SortFileView::__anon377d403c6b02

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4014 · function

```
SSourceControlChangelistsWidget::SortFileView::__anon377d403c6b02(const TSharedPtr<IChangelistTreeItem>& Lhs, const TSharedPtr<IChangelistTreeItem>& Rhs)
```

Лямбда AST · строки 4014–4032

```
4013 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
4015 Объявляет — int32 Result = PrimaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs));
4016 Если (Result > 0)
4018   Возвращает true
4020 Иначе
4020   Если (Result < 0 || !SecondaryCompare)
4022     Возвращает false
4024   Иначе
4024     Если (SecondarySortMode == EColumnSortMode::Ascending)
4026       Возвращает SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) < 0
4028     Иначе
4030       Возвращает SecondaryCompare(static_cast<IFileViewTreeItem&>(*Lhs), static_cast<IFileViewTreeItem&>(*Rhs)) > 0
```

<a id="sym-1102468"></a>

## SSourceControlChangelistsWidget::OnChangelistSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4036 · function

```
void SSourceControlChangelistsWidget::OnChangelistSearchTextChanged(const FText & InFilterText)
```

AST · строки 4036–4040

```
4038 Вызывает ChangelistTextFilter->SetRawFilterText(InFilterText)
4039 Вызывает ChangelistExpandableArea->GetSearchBox()->SetError(ChangelistTextFilter->GetFilterErrorText())
```

<a id="sym-1102469"></a>

## SSourceControlChangelistsWidget::OnUncontrolledChangelistSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4042 · function

```
void SSourceControlChangelistsWidget::OnUncontrolledChangelistSearchTextChanged(const FText & InFilterText)
```

AST · строки 4042–4046

```
4044 Вызывает UncontrolledChangelistTextFilter->SetRawFilterText(InFilterText)
4045 Вызывает UncontrolledChangelistExpandableArea->GetSearchBox()->SetError(UncontrolledChangelistTextFilter->GetFilterErrorText())
```

<a id="sym-1102470"></a>

## SSourceControlChangelistsWidget::OnFileSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4048 · function

```
void SSourceControlChangelistsWidget::OnFileSearchTextChanged(const FText & InFilterText)
```

AST · строки 4048–4052

```
4050 Вызывает FileTextFilter->SetRawFilterText(InFilterText)
4051 Вызывает FileSearchBox->SetError(FileTextFilter->GetFilterErrorText())
```

<a id="sym-1102471"></a>

## SSourceControlChangelistsWidget::PopulateItemSearchStrings

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4054 · function

```
void SSourceControlChangelistsWidget::PopulateItemSearchStrings(const IChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

AST · строки 4054–4088

```
4056 Выбор ветви — switch (Item.GetTreeItemType())
4058   Ветка IChangelistTreeItem::Changelist
4059     Вызывает SChangelistTableRow::PopulateSearchString(static_cast<const FChangelistTreeItem&>(Item), OutStrings)
4060     Выходит из ближайшего цикла или switch — break;
4062   Ветка IChangelistTreeItem::ShelvedChangelist
4063     Вызывает SShelvedFilesTableRow::PopulateSearchString(static_cast<const FShelvedChangelistTreeItem&>(Item), OutStrings)
4064     Выходит из ближайшего цикла или switch — break;
4066   Ветка IChangelistTreeItem::UncontrolledChangelist
4067     Вызывает SUncontrolledChangelistTableRow::PopulateSearchString(static_cast<const FUncontrolledChangelistTreeItem&>(Item), OutStrings)
4068     Выходит из ближайшего цикла или switch — break;
4070   Ветка IChangelistTreeItem::File
4071   Ветка IChangelistTreeItem::ShelvedFile
4072     Вызывает SFileTableRow::PopulateSearchString( static_cast<const FFileTreeItem&>(Item), bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default, OutStrings)
4076     Выходит из ближайшего цикла или switch — break;
4078   Ветка IChangelistTreeItem::OfflineFile
4079     Вызывает SOfflineFileTableRow::PopulateSearchString( static_cast<const FOfflineFileTreeItem&>(Item), bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default, OutStrings)
4083     Выходит из ближайшего цикла или switch — break;
4085   Ветка default
4086     Вызывает checkNoEntry()
```

<a id="sym-1102472"></a>

## SSourceControlChangelistsWidget::OnUnsavedAssetChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4090 · function

```
void SSourceControlChangelistsWidget::OnUnsavedAssetChanged(const FString &)
```

Передаёт управление OnRefreshUI с аргументами ERefreshFlags::UnsavedAssets. Сам вызов записан как отдельная инструкция.

AST · строки 4090–4093

```
4092 Вызывает OnRefreshUI(ERefreshFlags::UnsavedAssets)
```

<a id="sym-1102473"></a>

## SSourceControlChangelistsWidget::OnPackageSaved

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4095 · function

```
void SSourceControlChangelistsWidget::OnPackageSaved(const FString & PackageFilename,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

Передаёт управление OutdatedTimestampFiles.Emplace с аргументами PackageFilename. Сам вызов записан как отдельная инструкция.

AST · строки 4095–4098

```
4097 Вызывает OutdatedTimestampFiles.Emplace(PackageFilename)
```

<a id="sym-1102474"></a>

## SSourceControlChangelistsWidget::OnPluginEdited

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4100 · function

```
void SSourceControlChangelistsWidget::OnPluginEdited(IPlugin & InPlugin)
```

Выполняет присваивание bShouldRefreshVersePaths из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4100–4104

```
4103 Записывает в bShouldRefreshVersePaths значение true
```

<a id="sym-1102475"></a>

## SSourceControlChangelistsWidget::GetActiveFileListView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.cpp, строка 4106 · function

```
SListView<FChangelistTreeItemPtr> & SSourceControlChangelistsWidget::GetActiveFileListView() const
```

Границы Ctags · строки 4106–4109

```
4108 Возвращает *StaticCastSharedPtr<SListView<FChangelistTreeItemPtr>>(FileListViewSwitcher->GetActiveWidget())
```

<a id="sym-1102476"></a>

## SSourceControlChangelistsWidget::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 33 · function

```
SSourceControlChangelistsWidget::SLATE_BEGIN_ARGS(SSourceControlChangelistsWidget)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1102477"></a>

## SSourceControlChangelistsWidget::SLATE_END_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 34 · prototype

```
SSourceControlChangelistsWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1102478"></a>

## SSourceControlChangelistsWidget::~SSourceControlChangelistsWidget

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 38 · prototype

```
SSourceControlChangelistsWidget::~SSourceControlChangelistsWidget()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102296)

<a id="sym-1102479"></a>

## SSourceControlChangelistsWidget::SetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 41 · prototype

```
void SSourceControlChangelistsWidget::SetSelectedFiles(const TArray<FString> & Filenames)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102348)

Комментарий исходника

```
Set selected files
```

<a id="sym-1102480"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::DoWork

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 57 · prototype

```
void SSourceControlChangelistsWidget::FAsyncTimestampUpdater::DoWork()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102272)

<a id="sym-1102481"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::CanAbandon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 58 · function

```
bool SSourceControlChangelistsWidget::FAsyncTimestampUpdater::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1102482"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::Abandon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 59 · function

```
void SSourceControlChangelistsWidget::FAsyncTimestampUpdater::Abandon()
```

Выполняет присваивание bAbandon из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в bAbandon значение true
```

<a id="sym-1102483"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::GetStatId

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 60 · function

```
TStatId SSourceControlChangelistsWidget::FAsyncTimestampUpdater::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TStatId()
```

<a id="sym-1102484"></a>

## SSourceControlChangelistsWidget::FAsyncTimestampUpdater::Name

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 61 · function

```
const TCHAR * SSourceControlChangelistsWidget::FAsyncTimestampUpdater::Name()
```

Возвращает результат TEXT с аргументами "SourceControlChangelistsTimestampUpdater". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает TEXT("SourceControlChangelistsTimestampUpdater")
```

<a id="sym-1102485"></a>

## SSourceControlChangelistsWidget::MakeToolBar

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 69 · prototype

```
TSharedRef<SWidget> SSourceControlChangelistsWidget::MakeToolBar()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102297)

<a id="sym-1102486"></a>

## SSourceControlChangelistsWidget::CreateChangelistTreeView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 70 · prototype

```
TSharedRef<STreeView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateChangelistTreeView(TArray<TSharedPtr<IChangelistTreeItem>> & ItemSources)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102434)

<a id="sym-1102487"></a>

## SSourceControlChangelistsWidget::CreateChangelistFilesView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 71 · prototype

```
TSharedRef<SListView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateChangelistFilesView()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102435)

<a id="sym-1102488"></a>

## SSourceControlChangelistsWidget::CreateUnsavedAssetsFilesView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 72 · prototype

```
TSharedRef<SListView<FChangelistTreeItemPtr>> SSourceControlChangelistsWidget::CreateUnsavedAssetsFilesView()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102440)

<a id="sym-1102489"></a>

## SSourceControlChangelistsWidget::OnGenerateRow

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 74 · prototype

```
TSharedRef<ITableRow> SSourceControlChangelistsWidget::OnGenerateRow(FChangelistTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1102490"></a>

## SSourceControlChangelistsWidget::OnGetChangelistChildren

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 75 · prototype

```
void SSourceControlChangelistsWidget::OnGetChangelistChildren(FChangelistTreeItemPtr InParent,TArray<FChangelistTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102456)

<a id="sym-1102491"></a>

## SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 76 · prototype

```
void SSourceControlChangelistsWidget::OnFileViewHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102441)

<a id="sym-1102492"></a>

## SSourceControlChangelistsWidget::GetColumnSortPriority

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 78 · prototype

```
EColumnSortPriority::Type SSourceControlChangelistsWidget::GetColumnSortPriority(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102459)

<a id="sym-1102493"></a>

## SSourceControlChangelistsWidget::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 79 · prototype

```
EColumnSortMode::Type SSourceControlChangelistsWidget::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102460)

<a id="sym-1102494"></a>

## SSourceControlChangelistsWidget::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 80 · prototype

```
void SSourceControlChangelistsWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102461)

<a id="sym-1102495"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByFileStatusIcon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 81 · prototype

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByFileStatusIcon() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102462)

<a id="sym-1102496"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByFileShelveIcon

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 82 · prototype

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByFileShelveIcon() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102463)

<a id="sym-1102497"></a>

## SSourceControlChangelistsWidget::IsFileViewSortedByLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 83 · prototype

```
bool SSourceControlChangelistsWidget::IsFileViewSortedByLastModifiedTimestamp() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102464)

<a id="sym-1102498"></a>

## SSourceControlChangelistsWidget::SortFileView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 84 · prototype

```
void SSourceControlChangelistsWidget::SortFileView()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102465)

<a id="sym-1102499"></a>

## SSourceControlChangelistsWidget::OnChangelistSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 86 · prototype

```
void SSourceControlChangelistsWidget::OnChangelistSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102468)

<a id="sym-1102500"></a>

## SSourceControlChangelistsWidget::OnUncontrolledChangelistSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 87 · prototype

```
void SSourceControlChangelistsWidget::OnUncontrolledChangelistSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102469)

<a id="sym-1102501"></a>

## SSourceControlChangelistsWidget::OnFileSearchTextChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 88 · prototype

```
void SSourceControlChangelistsWidget::OnFileSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102470)

<a id="sym-1102502"></a>

## SSourceControlChangelistsWidget::PopulateItemSearchStrings

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 89 · prototype

```
void SSourceControlChangelistsWidget::PopulateItemSearchStrings(const IChangelistTreeItem & Item,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102471)

<a id="sym-1102503"></a>

## SSourceControlChangelistsWidget::OnUnsavedAssetChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 90 · prototype

```
void SSourceControlChangelistsWidget::OnUnsavedAssetChanged(const FString & Filepath)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102472)

<a id="sym-1102504"></a>

## SSourceControlChangelistsWidget::OnFilesDragged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 92 · prototype

```
FReply SSourceControlChangelistsWidget::OnFilesDragged(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102454)

<a id="sym-1102505"></a>

## SSourceControlChangelistsWidget::OnUnsavedAssetsDragged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 93 · prototype

```
FReply SSourceControlChangelistsWidget::OnUnsavedAssetsDragged(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102455)

<a id="sym-1102506"></a>

## SSourceControlChangelistsWidget::RequestChangelistsRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 95 · prototype

```
void SSourceControlChangelistsWidget::RequestChangelistsRefresh()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102305)

<a id="sym-1102507"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 96 · prototype

```
void SSourceControlChangelistsWidget::RequestFileStatusRefresh(const IChangelistTreeItem & Changelist)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102306)

<a id="sym-1102508"></a>

## SSourceControlChangelistsWidget::RequestFileStatusRefresh

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 97 · prototype

```
void SSourceControlChangelistsWidget::RequestFileStatusRefresh(TSet<FString> && Pathnames)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102310)

<a id="sym-1102509"></a>

## SSourceControlChangelistsWidget::OnRefreshUI

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 98 · prototype

```
void SSourceControlChangelistsWidget::OnRefreshUI(ERefreshFlags RefreshFlags)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102336)

<a id="sym-1102510"></a>

## SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 99 · prototype

```
void SSourceControlChangelistsWidget::OnRefreshUnsavedAssetsWidgets(int64 CurrUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102315)

<a id="sym-1102511"></a>

## SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 100 · prototype

```
void SSourceControlChangelistsWidget::OnRefreshSourceControlWidgets(int64 CurreUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102321)

<a id="sym-1102512"></a>

## SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 101 · prototype

```
void SSourceControlChangelistsWidget::OnRefreshUncontrolledChangelistWidgets(int64 CurreUpdateNum,const TFunction<void (TSharedPtr<IFileViewTreeItem> &)> & AddItemToFileView)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102328)

<a id="sym-1102513"></a>

## SSourceControlChangelistsWidget::ClearChangelistsTree

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 102 · prototype

```
void SSourceControlChangelistsWidget::ClearChangelistsTree()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102314)

<a id="sym-1102514"></a>

## SSourceControlChangelistsWidget::OnOpenContextMenu

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 104 · prototype

```
TSharedPtr<SWidget> SSourceControlChangelistsWidget::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102427)

<a id="sym-1102515"></a>

## SSourceControlChangelistsWidget::GetCurrentChangelistState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 107 · prototype

```
FSourceControlChangelistStatePtr SSourceControlChangelistsWidget::GetCurrentChangelistState() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102342)

Комментарий исходника

```
Returns the currently selected changelist state ptr or null in invalid cases
```

<a id="sym-1102516"></a>

## SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelistState

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 108 · prototype

```
FUncontrolledChangelistStatePtr SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelistState() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102343)

<a id="sym-1102517"></a>

## SSourceControlChangelistsWidget::GetCurrentChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 109 · prototype

```
FSourceControlChangelistPtr SSourceControlChangelistsWidget::GetCurrentChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102344)

<a id="sym-1102518"></a>

## SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 110 · prototype

```
TOptional<FUncontrolledChangelist> SSourceControlChangelistsWidget::GetCurrentUncontrolledChangelist() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102345)

<a id="sym-1102519"></a>

## SSourceControlChangelistsWidget::GetChangelistStateFromSelection

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 111 · prototype

```
FSourceControlChangelistStatePtr SSourceControlChangelistsWidget::GetChangelistStateFromSelection()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102346)

<a id="sym-1102520"></a>

## SSourceControlChangelistsWidget::GetChangelistFromSelection

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 112 · prototype

```
FSourceControlChangelistPtr SSourceControlChangelistsWidget::GetChangelistFromSelection()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102347)

<a id="sym-1102521"></a>

## SSourceControlChangelistsWidget::GetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 115 · prototype

```
TArray<FString> SSourceControlChangelistsWidget::GetSelectedFiles()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102352)

Комментарий исходника

```
Returns list of currently selected files
```

<a id="sym-1102522"></a>

## SSourceControlChangelistsWidget::HasFilesSelected

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 116 · prototype

```
bool SSourceControlChangelistsWidget::HasFilesSelected() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102351)

<a id="sym-1102523"></a>

## SSourceControlChangelistsWidget::GetSelectedShelvedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 119 · prototype

```
TArray<FString> SSourceControlChangelistsWidget::GetSelectedShelvedFiles()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102356)

Комментарий исходника

```
Returns list of currently selected shelved files
```

<a id="sym-1102524"></a>

## SSourceControlChangelistsWidget::HasShelvedFilesSelected

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 120 · prototype

```
bool SSourceControlChangelistsWidget::HasShelvedFilesSelected() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102355)

<a id="sym-1102525"></a>

## SSourceControlChangelistsWidget::GetSelectedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 127 · prototype

```
void SSourceControlChangelistsWidget::GetSelectedFiles(TArray<FString> & OutControlledFiles,TArray<FString> & OutUncontrolledFiles)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102353)

Комментарий исходника

```
Splits selected files between Controlled and Uncontrolled files.
@param 	OutControlledFiles 		Selected source controlled files will be added to this array.
@param 	OutUncontrolledFiles	Selected uncontrolled files will be added to this array.
```

<a id="sym-1102526"></a>

## SSourceControlChangelistsWidget::GetSelectedFileStates

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 134 · prototype

```
void SSourceControlChangelistsWidget::GetSelectedFileStates(TArray<FSourceControlStateRef> & OutControlledFileStates,TArray<FSourceControlStateRef> & OutUncontrolledFileStates)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102354)

Комментарий исходника

```
Splits selected files between Controlled and Uncontrolled files.
@param 	OutControlledFileStates 	Selected source controlled file states will be added to this array.
@param 	OutUncontrolledFileStates	Selected uncontrolled file states will be added to this array.
```

<a id="sym-1102527"></a>

## SSourceControlChangelistsWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 137 · prototype

```
FReply SSourceControlChangelistsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102366)

Комментарий исходника

```
Intercept Enter and Delete key presses to Submit or Delete the selected changelist (if conditions are met)
```

<a id="sym-1102528"></a>

## SSourceControlChangelistsWidget::OnNewChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 140 · prototype

```
void SSourceControlChangelistsWidget::OnNewChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102367)

Комментарий исходника

```
Changelist operations
```

<a id="sym-1102529"></a>

## SSourceControlChangelistsWidget::OnDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 141 · prototype

```
void SSourceControlChangelistsWidget::OnDeleteChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102369)

<a id="sym-1102530"></a>

## SSourceControlChangelistsWidget::CanDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 142 · prototype

```
bool SSourceControlChangelistsWidget::CanDeleteChangelist() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102371)

<a id="sym-1102531"></a>

## SSourceControlChangelistsWidget::CanDeleteChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 143 · prototype

```
bool SSourceControlChangelistsWidget::CanDeleteChangelist(FText * OutFailureMessage) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102372)

<a id="sym-1102532"></a>

## SSourceControlChangelistsWidget::OnEditChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 144 · prototype

```
void SSourceControlChangelistsWidget::OnEditChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102373)

<a id="sym-1102533"></a>

## SSourceControlChangelistsWidget::OnSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 145 · prototype

```
void SSourceControlChangelistsWidget::OnSubmitChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102396)

<a id="sym-1102534"></a>

## SSourceControlChangelistsWidget::GetCanSubmitChangelistToolTip

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 146 · prototype

```
FText SSourceControlChangelistsWidget::GetCanSubmitChangelistToolTip() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102400)

<a id="sym-1102535"></a>

## SSourceControlChangelistsWidget::CanSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 147 · prototype

```
bool SSourceControlChangelistsWidget::CanSubmitChangelist() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102401)

<a id="sym-1102536"></a>

## SSourceControlChangelistsWidget::CanSubmitChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 148 · prototype

```
bool SSourceControlChangelistsWidget::CanSubmitChangelist(FText * OutFailureMessage) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102402)

<a id="sym-1102537"></a>

## SSourceControlChangelistsWidget::OnValidateChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 149 · prototype

```
void SSourceControlChangelistsWidget::OnValidateChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102403)

<a id="sym-1102538"></a>

## SSourceControlChangelistsWidget::CanValidateChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 150 · prototype

```
bool SSourceControlChangelistsWidget::CanValidateChangelist() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102405)

<a id="sym-1102539"></a>

## SSourceControlChangelistsWidget::OnNewUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 153 · prototype

```
void SSourceControlChangelistsWidget::OnNewUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102406)

Комментарий исходника

```
Uncontrolled Changelist operations
```

<a id="sym-1102540"></a>

## SSourceControlChangelistsWidget::OnEditUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 154 · prototype

```
void SSourceControlChangelistsWidget::OnEditUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102408)

<a id="sym-1102541"></a>

## SSourceControlChangelistsWidget::CanEditUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 155 · prototype

```
bool SSourceControlChangelistsWidget::CanEditUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102410)

<a id="sym-1102542"></a>

## SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 156 · prototype

```
void SSourceControlChangelistsWidget::OnDeleteUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102411)

<a id="sym-1102543"></a>

## SSourceControlChangelistsWidget::CanDeleteUncontrolledChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 157 · prototype

```
bool SSourceControlChangelistsWidget::CanDeleteUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102413)

<a id="sym-1102544"></a>

## SSourceControlChangelistsWidget::OnRevertUnchanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 160 · prototype

```
void SSourceControlChangelistsWidget::OnRevertUnchanged()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102374)

Комментарий исходника

```
Changelist & File operations
```

<a id="sym-1102545"></a>

## SSourceControlChangelistsWidget::CanRevertUnchanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 161 · prototype

```
bool SSourceControlChangelistsWidget::CanRevertUnchanged()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102376)

<a id="sym-1102546"></a>

## SSourceControlChangelistsWidget::OnRevert

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 162 · prototype

```
void SSourceControlChangelistsWidget::OnRevert()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102377)

<a id="sym-1102547"></a>

## SSourceControlChangelistsWidget::CanRevert

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 163 · prototype

```
bool SSourceControlChangelistsWidget::CanRevert()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102382)

<a id="sym-1102548"></a>

## SSourceControlChangelistsWidget::OnShelve

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 164 · prototype

```
void SSourceControlChangelistsWidget::OnShelve()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102383)

<a id="sym-1102549"></a>

## SSourceControlChangelistsWidget::OnUnshelve

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 167 · prototype

```
void SSourceControlChangelistsWidget::OnUnshelve()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102385)

Комментарий исходника

```
Changelist & shelved files operations
```

<a id="sym-1102550"></a>

## SSourceControlChangelistsWidget::OnDeleteShelvedFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 168 · prototype

```
void SSourceControlChangelistsWidget::OnDeleteShelvedFiles()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102390)

<a id="sym-1102551"></a>

## SSourceControlChangelistsWidget::TryMoveFiles

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 171 · prototype

```
TValueOrError<void,void> SSourceControlChangelistsWidget::TryMoveFiles()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102414)

Комментарий исходника

```
Files operations
```

<a id="sym-1102552"></a>

## SSourceControlChangelistsWidget::OnShowHistory

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 172 · prototype

```
void SSourceControlChangelistsWidget::OnShowHistory()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102420)

<a id="sym-1102553"></a>

## SSourceControlChangelistsWidget::OnDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 173 · prototype

```
void SSourceControlChangelistsWidget::OnDiffAgainstDepot()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102421)

<a id="sym-1102554"></a>

## SSourceControlChangelistsWidget::CanDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 174 · prototype

```
bool SSourceControlChangelistsWidget::CanDiffAgainstDepot()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102422)

<a id="sym-1102555"></a>

## SSourceControlChangelistsWidget::OnDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 177 · prototype

```
void SSourceControlChangelistsWidget::OnDiffAgainstWorkspace()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102423)

Комментарий исходника

```
Shelved files operations
```

<a id="sym-1102556"></a>

## SSourceControlChangelistsWidget::CanDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 178 · prototype

```
bool SSourceControlChangelistsWidget::CanDiffAgainstWorkspace()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102424)

<a id="sym-1102557"></a>

## SSourceControlChangelistsWidget::OnSaveAssetsInChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 181 · prototype

```
void SSourceControlChangelistsWidget::OnSaveAssetsInChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102425)

Комментарий исходника

```
Save assets in changelist operations
```

<a id="sym-1102558"></a>

## SSourceControlChangelistsWidget::CanSaveAssetsInChangelist

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 182 · prototype

```
bool SSourceControlChangelistsWidget::CanSaveAssetsInChangelist()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102426)

<a id="sym-1102559"></a>

## SSourceControlChangelistsWidget::OnUncontrolledChangelistStateChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 185 · prototype

```
void SSourceControlChangelistsWidget::OnUncontrolledChangelistStateChanged()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102341)

Комментарий исходника

```
Uncontrolled changelist module callback.
```

<a id="sym-1102560"></a>

## SSourceControlChangelistsWidget::OnSourceControlProviderChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 188 · prototype

```
void SSourceControlChangelistsWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102338)

Комментарий исходника

```
Source control callbacks
```

<a id="sym-1102561"></a>

## SSourceControlChangelistsWidget::OnSourceControlStateChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 189 · prototype

```
void SSourceControlChangelistsWidget::OnSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102339)

<a id="sym-1102562"></a>

## SSourceControlChangelistsWidget::OnItemDoubleClicked

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 190 · prototype

```
void SSourceControlChangelistsWidget::OnItemDoubleClicked(TSharedPtr<IChangelistTreeItem> Item)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102457)

<a id="sym-1102563"></a>

## SSourceControlChangelistsWidget::OnChangelistSelectionChanged

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 191 · prototype

```
void SSourceControlChangelistsWidget::OnChangelistSelectionChanged(TSharedPtr<IChangelistTreeItem> SelectedItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102458)

<a id="sym-1102564"></a>

## SSourceControlChangelistsWidget::OnChangelistsStatusUpdated

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 192 · prototype

```
void SSourceControlChangelistsWidget::OnChangelistsStatusUpdated(const TSharedRef<ISourceControlOperation> & InOperation,ECommandResult::Type InType)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102340)

<a id="sym-1102565"></a>

## SSourceControlChangelistsWidget::OnStartSourceControlOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 194 · prototype

```
void SSourceControlChangelistsWidget::OnStartSourceControlOperation(TSharedRef<ISourceControlOperation> Operation,const FText & Message)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102364)

<a id="sym-1102566"></a>

## SSourceControlChangelistsWidget::OnEndSourceControlOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 195 · prototype

```
void SSourceControlChangelistsWidget::OnEndSourceControlOperation(const TSharedRef<ISourceControlOperation> & Operation,ECommandResult::Type InType)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102365)

<a id="sym-1102567"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 198 · prototype

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,TSharedPtr<ISourceControlChangelist> InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102360)

Комментарий исходника

```
Wrapper functions on top of the source control ones to display slow tasks for synchronous operations or toast notifications for async ones.
```

<a id="sym-1102568"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 199 · prototype

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,TSharedPtr<ISourceControlChangelist> InChangelist,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102358)

<a id="sym-1102569"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 200 · prototype

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,const EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102357)

<a id="sym-1102570"></a>

## SSourceControlChangelistsWidget::Execute

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 201 · prototype

```
void SSourceControlChangelistsWidget::Execute(const FText & Message,const TSharedRef<ISourceControlOperation> & InOperation,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102359)

<a id="sym-1102571"></a>

## SSourceControlChangelistsWidget::ExecuteUncontrolledChangelistOperation

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 202 · prototype

```
void SSourceControlChangelistsWidget::ExecuteUncontrolledChangelistOperation(const FText & Message,const TFunction<void ()> & UncontrolledChangelistTask)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102363)

<a id="sym-1102572"></a>

## SSourceControlChangelistsWidget::Tick

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 204 · prototype

```
void SSourceControlChangelistsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102303)

<a id="sym-1102573"></a>

## SSourceControlChangelistsWidget::EditChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 207 · prototype

```
void SSourceControlChangelistsWidget::EditChangelistDescription(const FText & InNewChangelistDescription,const FSourceControlChangelistStatePtr & InChangelistState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102299)

Комментарий исходника

```
Executes an operation to updates the changelist description of the provided changelist with a new description.
```

<a id="sym-1102574"></a>

## SSourceControlChangelistsWidget::OnPackageSaved

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 210 · prototype

```
void SSourceControlChangelistsWidget::OnPackageSaved(const FString & PackageFilename,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102473)

Комментарий исходника

```
Invoked when a package is saved, to refresh the last saved timestamp.
```

<a id="sym-1102575"></a>

## SSourceControlChangelistsWidget::OnPluginEdited

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 212 · prototype

```
void SSourceControlChangelistsWidget::OnPluginEdited(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102474)

<a id="sym-1102576"></a>

## SSourceControlChangelistsWidget::GetActiveFileListView

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 234 · prototype

```
SListView<FChangelistTreeItemPtr> & SSourceControlChangelistsWidget::GetActiveFileListView() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102475)

<a id="sym-1102577"></a>

## SSourceControlChangelistsWidget::StartRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 267 · prototype

```
void SSourceControlChangelistsWidget::StartRefreshStatus()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102311)

<a id="sym-1102578"></a>

## SSourceControlChangelistsWidget::TickRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 268 · prototype

```
void SSourceControlChangelistsWidget::TickRefreshStatus(double InDeltaTime)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102312)

<a id="sym-1102579"></a>

## SSourceControlChangelistsWidget::EndRefreshStatus

Source/Editor/SourceControlWindows/Private/SSourceControlChangelists.h, строка 269 · prototype

```
void SSourceControlChangelistsWidget::EndRefreshStatus()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102313)

<a id="sym-1102580"></a>

## SSourceControlCheckedOutDialog::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 29 · function

```
void SSourceControlCheckedOutDialog::Construct(const FArguments & InArgs)
```

AST · строки 29–226

```
31 Записывает в ParentFrame значение InArgs._ParentWindow
32 Записывает в SortByColumn значение SourceControlFileViewColumn::Name::Id()
33 Записывает в SortMode значение EColumnSortMode::Ascending
34 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
36 Вызывает ListViewItems.Reserve(InArgs._Items.Num())
37 Перебор — for (const auto & Item : InArgs._Items)
39   Вызывает ListViewItems.Add(MakeShared<FFileTreeItem>(Item))
42 Объявляет — TSharedPtr<SHeaderRow> HeaderRowWidget;
43 Записывает в HeaderRowWidget значение SNew(SHeaderRow)
45 Объявляет — bool bShowColumnAssetName = InArgs._ShowColumnAssetName;
46 Объявляет — bool bShowColumnAssetClass = InArgs._ShowColumnAssetClass;
47 Объявляет — bool bShowColumnUserName = InArgs._ShowColumnUserName;
49 Если (bShowColumnUserName)
51   Объявляет — bool bAnyCheckedOut = false;
52   Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItems)
54     Если (!static_cast<IFileViewTreeItem&>(*Item).GetCheckedOutBy().IsEmpty())
56       Записывает в bAnyCheckedOut значение true
57       Выходит из ближайшего цикла или switch — break;
60   Записывает в bShowColumnUserName значение bAnyCheckedOut
63 Если (bShowColumnAssetName)
65   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(LOCTEXT("AssetColumnLabel", "Asset")) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .SortMode(this, &SSourceControlCheckedOutDialog::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlCheckedOutDialog::OnColumnSortModeChanged) .FillWidth(1.5f) )
74   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(LOCTEXT("FileColumnLabel", "File")) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .SortMode(this, &SSourceControlCheckedOutDialog::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlCheckedOutDialog::OnColumnSortModeChanged) .FillWidth(3.0f) )
84 Если (bShowColumnAssetClass)
86   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .SortMode(this, &SSourceControlCheckedOutDialog::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlCheckedOutDialog::OnColumnSortModeChanged) .FillWidth(1.0f) )
96 Если (bShowColumnUserName)
98   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::CheckedOutByUser::Id()) .DefaultLabel(SourceControlFileViewColumn::CheckedOutByUser::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::CheckedOutByUser::GetToolTipText()) .SortMode(this, &SSourceControlCheckedOutDialog::GetColumnSortMode, SourceControlFileViewColumn::CheckedOutByUser::Id()) .OnSort(this, &SSourceControlCheckedOutDialog::OnColumnSortModeChanged) .FillWidth(1.0f) )
108 Объявляет — TSharedPtr<SHorizontalBox> ButtonsBox = SNew(SHorizontalBox);
110 Объявляет — bool bShowCheckBox = !InArgs._CheckBoxText.IsEmpty();
111 Если (bShowCheckBox)
113   Записывает в CheckBox значение SNew(SCheckBox)
114   Вызывает CheckBox->SetIsChecked(ECheckBoxState::Checked)
116   Операция — ButtonsBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0) [ CheckBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 5) [ SNew(STextBlock) .Text(InArgs._CheckBoxText) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(5, 0) [ SAssignNew(CloseButton, SPrimaryButton) .Text(InArgs._CloseText) .OnClicked(this, &SSourceControlCheckedOutDialog::CloseClicked) ] ]
147 Иначе
149   Операция — ButtonsBox->AddSlot() .AutoWidth() .Padding(5, 0) [ SAssignNew(CloseButton, SPrimaryButton) .Text(InArgs._CloseText) .OnClicked(this, &SSourceControlCheckedOutDialog::CloseClicked) ]
159 Объявляет — TSharedPtr<SVerticalBox> Contents;
161 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(16.f) [ SAssignNew(Contents, SVerticalBox) ] ]
171 Операция — Contents->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text(InArgs._MessageText) .AutoWrapText(true) ] ]
194 Операция — Contents->AddSlot() .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SNew(SBorder) .Visibility_Lambda([this]() -> EVisibility { return ListViewItems.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SBox) .HeightOverride(200.0f) .WidthOverride(800.0f) [ SAssignNew(ListView, SListView<FChangelistTreeItemPtr>) .ListItemsSource(&ListViewItems) .OnGenerateRow(this, &SSourceControlCheckedOutDialog::OnGenerateRowForList) .HeaderRow(HeaderRowWidget) .SelectionMode(ESelectionMode::Single) ] ] ]
216 Операция — Contents->AddSlot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) .HAlign(bShowCheckBox ? HAlign_Fill : HAlign_Right) .VAlign(VAlign_Bottom) [ ButtonsBox.ToSharedRef() ]
225 Вызывает RequestSort()
```

<a id="sym-1102581"></a>

## SSourceControlCheckedOutDialog::Construct::__anon692790760102

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 199 · function

```
EVisibility SSourceControlCheckedOutDialog::Construct::__anon692790760102()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Возвращает ListViewItems.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102582"></a>

## SSourceControlCheckedOutDialog::OnGenerateRowForList

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 228 · function

```
TSharedRef<ITableRow> SSourceControlCheckedOutDialog::OnGenerateRowForList(FChangelistTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 228–236

```
230 Объявляет — TSharedRef<ITableRow> Row = SNew(SFileTableRow, OwnerTable) .TreeItemToVisualize(InItem) .PathFlags(bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default);
235 Возвращает Row
```

<a id="sym-1102583"></a>

## SSourceControlCheckedOutDialog::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 238 · function

```
EColumnSortMode::Type SSourceControlCheckedOutDialog::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 238–246

```
240 Если (SortByColumn != ColumnId)
242   Возвращает EColumnSortMode::None
245 Возвращает SortMode
```

<a id="sym-1102584"></a>

## SSourceControlCheckedOutDialog::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 248 · function

```
void SSourceControlCheckedOutDialog::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 248–254

```
250 Записывает в SortByColumn значение ColumnId
251 Записывает в SortMode значение InSortMode
253 Вызывает RequestSort()
```

<a id="sym-1102585"></a>

## SSourceControlCheckedOutDialog::RequestSort

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 256 · function

```
void SSourceControlCheckedOutDialog::RequestSort()
```

AST · строки 256–261

```
258 Вызывает SortTree()
260 Вызывает ListView->RequestListRefresh()
```

<a id="sym-1102586"></a>

## SSourceControlCheckedOutDialog::SortTree

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 263 · function

```
void SSourceControlCheckedOutDialog::SortTree()
```

AST · строки 263–277

```
265 Объявляет — TFunction<bool(const IFileViewTreeItem&, const IFileViewTreeItem&)> SortPredicate = SourceControlFileViewColumn::GetSortPredicate( SortMode, SortByColumn, bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default);
267 Если (SortPredicate)
269   Вызывает Algo::SortBy( ListViewItems, [](const FChangelistTreeItemPtr& ListViewItem) -> const IFileViewTreeItem& { return static_cast<IFileViewTreeItem&>(*ListViewItem); }, SortPredicate)
```

<a id="sym-1102587"></a>

## SSourceControlCheckedOutDialog::SortTree::__anon692790760202

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 272 · function

```
const IFileViewTreeItem & SSourceControlCheckedOutDialog::SortTree::__anon692790760202(const FChangelistTreeItemPtr& ListViewItem)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — []
273 Возвращает static_cast<IFileViewTreeItem&>(*ListViewItem)
```

<a id="sym-1102588"></a>

## SSourceControlCheckedOutDialog::CloseClicked

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 279 · function

```
FReply SSourceControlCheckedOutDialog::CloseClicked()
```

AST · строки 279–284

```
281 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
283 Возвращает FReply::Handled()
```

<a id="sym-1102589"></a>

## SSourceControlCheckedOutDialog::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.cpp, строка 286 · function

```
FReply SSourceControlCheckedOutDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 286–294

```
288 Если ((InKeyEvent.GetKey() == EKeys::Escape && CloseButton.IsValid()))
290   Возвращает CloseClicked()
293 Возвращает FReply::Unhandled()
```

<a id="sym-1102590"></a>

## SSourceControlCheckedOutDialog::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 21 · function

```
SSourceControlCheckedOutDialog::SLATE_BEGIN_ARGS(SSourceControlCheckedOutDialog)
```

AST · строки 21–30

```
22 Инициализирует — : _ParentWindow() , _Items() , _ShowColumnAssetName(true) , _ShowColumnAssetClass(true) , _ShowColumnUserName(true) , _MessageText() , _CloseText() , _CheckBoxText()
30 Пустое тело функции.
```

<a id="sym-1102591"></a>

## SSourceControlCheckedOutDialog::SLATE_ARGUMENT

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 32 · prototype

```
SSourceControlCheckedOutDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1102592"></a>

## SSourceControlCheckedOutDialog::IsCheckBoxChecked

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 47 · function

```
bool SSourceControlCheckedOutDialog::IsCheckBoxChecked()
```

AST · строки 47–47

```
47 Возвращает CheckBox.IsValid() ? CheckBox->IsChecked() : false
```

<a id="sym-1102593"></a>

## SSourceControlCheckedOutDialog::OnGenerateRowForList

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 51 · prototype

```
TSharedRef<ITableRow> SSourceControlCheckedOutDialog::OnGenerateRowForList(FChangelistTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102582)

Комментарий исходника

```
Callback to generate ListBoxRows
```

<a id="sym-1102594"></a>

## SSourceControlCheckedOutDialog::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 60 · prototype

```
EColumnSortMode::Type SSourceControlCheckedOutDialog::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102583)

Комментарий исходника

```
Returns the current column sort mode (ascending or descending) if the ColumnId parameter matches the current
column to be sorted by, otherwise returns EColumnSortMode_None.

@param	ColumnId	Column ID to query sort mode for.
@return	The sort mode for the column, or EColumnSortMode_None if it is not known.
```

<a id="sym-1102595"></a>

## SSourceControlCheckedOutDialog::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 68 · prototype

```
void SSourceControlCheckedOutDialog::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102584)

Комментарий исходника

```
Callback for SHeaderRow::Column::OnSort, called when the column to sort by is changed.

@param	ColumnId	The new column to sort by
@param	InSortMode	The sort mode (ascending or descending)
```

<a id="sym-1102596"></a>

## SSourceControlCheckedOutDialog::RequestSort

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 74 · prototype

```
void SSourceControlCheckedOutDialog::RequestSort()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102585)

Комментарий исходника

```
Requests that the source list data be sorted according to the current sort column and mode,
and refreshes the list view.
```

<a id="sym-1102597"></a>

## SSourceControlCheckedOutDialog::SortTree

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 79 · prototype

```
void SSourceControlCheckedOutDialog::SortTree()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102586)

Комментарий исходника

```
Sorts the source list data according to the current sort column and mode.
```

<a id="sym-1102598"></a>

## SSourceControlCheckedOutDialog::CloseClicked

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 82 · prototype

```
FReply SSourceControlCheckedOutDialog::CloseClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102588)

Комментарий исходника

```
Called when the cancel button is clicked
```

<a id="sym-1102599"></a>

## SSourceControlCheckedOutDialog::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlCheckedOutDialog.h, строка 86 · prototype

```
FReply SSourceControlCheckedOutDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102589)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1102600"></a>

## IChangelistTreeItem::GetParent

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 37 · function

```
FChangelistTreeItemPtr IChangelistTreeItem::GetParent() const
```

AST · строки 37–40

```
39 Возвращает Parent
```

<a id="sym-1102601"></a>

## IChangelistTreeItem::GetChildren

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 42 · function

```
const TArray<FChangelistTreeItemPtr> & IChangelistTreeItem::GetChildren() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Children
```

<a id="sym-1102602"></a>

## IChangelistTreeItem::AddChild

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 47 · function

```
void IChangelistTreeItem::AddChild(TSharedRef<IChangelistTreeItem> Child)
```

AST · строки 47–51

```
49 Записывает в Child->Parent значение AsShared()
50 Вызывает Children.Add(MoveTemp(Child))
```

<a id="sym-1102603"></a>

## IChangelistTreeItem::RemoveChild

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 53 · function

```
void IChangelistTreeItem::RemoveChild(const TSharedRef<IChangelistTreeItem> & Child)
```

AST · строки 53–59

```
55 Если (Children.Remove(Child))
57   Записывает в Child->Parent значение nullptr
```

<a id="sym-1102604"></a>

## IChangelistTreeItem::RemoveAllChildren

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 61 · function

```
void IChangelistTreeItem::RemoveAllChildren()
```

AST · строки 61–68

```
63 Перебор — for (TSharedPtr<IChangelistTreeItem>& Child : Children)
65   Записывает в Child->Parent значение nullptr
67 Вызывает Children.Reset()
```

<a id="sym-1102605"></a>

## SSourceControlCommonPrivate::RetrieveAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 72 · function

```
FString SSourceControlCommonPrivate::RetrieveAssetName(const FAssetData & InAssetData)
```

AST · строки 72–98

```
74 Объявляет — static const FName NAME_ActorLabel(TEXT("ActorLabel"));
76 Если (InAssetData.FindTag(NAME_ActorLabel))
78   Объявляет — FString ResultAssetName;
79   Вызывает InAssetData.GetTagValue(NAME_ActorLabel, ResultAssetName)
80   Возвращает ResultAssetName
82 Иначе
82   Если (InAssetData.FindTag(FPrimaryAssetId::PrimaryAssetDisplayNameTag))
84     Объявляет — FString ResultAssetName;
85     Вызывает InAssetData.GetTagValue(FPrimaryAssetId::PrimaryAssetDisplayNameTag, ResultAssetName)
86     Возвращает ResultAssetName
88   Иначе
88     Если (InAssetData.AssetClassPath == UActorFolder::StaticClass()->GetClassPathName())
90       Объявляет — FString ActorFolderPath = UActorFolder::GetAssetRegistryInfoFromPackage(InAssetData.PackageName).GetDisplayName();
91       Если (!ActorFolderPath.IsEmpty())
93         Возвращает ActorFolderPath
97 Возвращает InAssetData.AssetName.ToString()
```

<a id="sym-1102606"></a>

## SSourceControlCommonPrivate::RetrieveAssetPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 100 · function

```
FString SSourceControlCommonPrivate::RetrieveAssetPath(const FAssetData & InAssetData)
```

AST · строки 100–112

```
102 Объявляет — int32 LastDot = -1;
103 Объявляет — FString Path = InAssetData.GetObjectPathString();
106 Если (Path.FindLastChar('.', LastDot))
108   Вызывает Path.LeftInline(LastDot)
111 Возвращает Path
```

<a id="sym-1102607"></a>

## SSourceControlCommonPrivate::RetrieveAssetTypeName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 114 · function

```
FString SSourceControlCommonPrivate::RetrieveAssetTypeName(const FAssetData & InAssetData)
```

AST · строки 114–126

```
116 Если (UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get())
118   Объявляет — const UAssetDefinition* AssetDefinition = AssetDefinitionRegistry->GetAssetDefinitionForAsset(InAssetData);
119   Если (AssetDefinition)
121     Возвращает AssetDefinition->GetAssetDisplayName().ToString()
125 Возвращает InAssetData.AssetClassPath.ToString()
```

<a id="sym-1102608"></a>

## SSourceControlCommonPrivate::GetUserFacingAsset

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 128 · function

```
const FAssetData * SSourceControlCommonPrivate::GetUserFacingAsset(const TArray<FAssetData> * Assets,int32 & OutNumUserFacingAssets)
```

AST · строки 128–147

```
130 Если (Assets == nullptr || Assets->IsEmpty())
132   Записывает в OutNumUserFacingAssets значение 0
133   Возвращает nullptr
136 Объявляет — auto IsNotRedirector = [](const FAssetData& InAssetData) { return !InAssetData.IsRedirector(); };
137 Записывает в OutNumUserFacingAssets значение Algo::CountIf(*Assets, IsNotRedirector)
139 Если (OutNumUserFacingAssets == 1)
141   Возвращает Algo::FindByPredicate(*Assets, IsNotRedirector)
143 Иначе
145   Возвращает Assets->GetData()
```

<a id="sym-1102609"></a>

## SSourceControlCommonPrivate::GetUserFacingAsset::__anon084a46d00102

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 136 · function

```
SSourceControlCommonPrivate::GetUserFacingAsset::__anon084a46d00102(const FAssetData& InAssetData)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает !InAssetData.IsRedirector()
```

<a id="sym-1102610"></a>

## SSourceControlCommonPrivate::RefreshAssetVersePathInternal

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 149 · function

```
bool SSourceControlCommonPrivate::RefreshAssetVersePathInternal(const TArray<FAssetData> * Assets,UE::Core::FVersePath & InOutAssetVersePath)
```

AST · строки 149–169

```
151 Объявляет — UE::Core::FVersePath TempAssetVersePath;
154 Объявляет — int32 NumUserFacingAsset = 0;
155 Объявляет — const FAssetData* AssetData = GetUserFacingAsset(Assets, NumUserFacingAsset);
156 Если (AssetData != nullptr && NumUserFacingAsset == 1)
158   Записывает в TempAssetVersePath значение AssetData->GetVersePath()
162 Если (TempAssetVersePath != InOutAssetVersePath)
164   Записывает в InOutAssetVersePath значение MoveTemp(TempAssetVersePath)
165   Возвращает true
168 Возвращает false
```

<a id="sym-1102611"></a>

## SSourceControlCommonPrivate::RefreshAssetInformationInternal

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 171 · function

```
void SSourceControlCommonPrivate::RefreshAssetInformationInternal(const TArray<FAssetData> * Assets,const FString & InFilename,FString & OutAssetName,FString & OutAssetPath,UE::Core::FVersePath & OutAssetVersePath,FString & OutAssetType,FString & OutAssetTypeName,FColor & OutAssetTypeColor)
```

AST · строки 171–257

```
174 Объявляет — FString TempAssetName = SSourceControlCommon::GetDefaultAssetName().ToString();
175 Объявляет — FString TempAssetPath;
176 Объявляет — UE::Core::FVersePath TempAssetVersePath;
177 Объявляет — FString TempAssetType = SSourceControlCommon::GetDefaultAssetType().ToString();
178 Объявляет — FString TempAssetTypeName = SSourceControlCommon::GetDefaultAssetType().ToString();
179 Объявляет — FColor TempAssetColor = FColor( // Copied from ContentBrowserCLR.cpp 127 + FColor::Red.R / 2, // Desaturate the colors a bit (GB colors were too.. much) 127 + FColor::Red.G / 2, 127 + FColor::Red.B / 2, 200);
185 Объявляет — const FString Extension = FPaths::GetExtension(InFilename);
186 Объявляет — bool bIsPackageExtension = FPackageName::IsPackageExtension(*Extension) || FPackageName::IsVerseExtension(*Extension);
190 Объявляет — int32 NumUserFacingAsset = 0;
191 Объявляет — const FAssetData* AssetData = GetUserFacingAsset(Assets, NumUserFacingAsset);
192 Если (AssetData != nullptr)
194   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
196   Записывает в TempAssetName значение RetrieveAssetName(*AssetData)
197   Записывает в TempAssetPath значение RetrieveAssetPath(*AssetData)
198   Записывает в TempAssetTypeName значение RetrieveAssetTypeName(*AssetData)
199   Записывает в TempAssetColor значение FColor::White
201   Если (NumUserFacingAsset > 1)
203     Записывает в TempAssetType значение SSourceControlCommon::GetDefaultMultipleAsset().ToString()
205     Перебор — for (const FAssetData& OtherAssetData : *Assets)
207       Если (AssetData != &OtherAssetData)
209         Обновляет TempAssetName операцией += с TEXT(";") + RetrieveAssetName(OtherAssetData)
213   Иначе
215     Записывает в TempAssetType значение AssetData->AssetClassPath.ToString()
217     Если (AssetToolsModule.Get().GetOnShowingContentVersePath().IsBound())
219       Записывает в TempAssetVersePath значение AssetData->GetVersePath()
222     Объявляет — const TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetData->GetClass()).Pin();
224     Если (AssetTypeActions.IsValid())
226       Записывает в TempAssetColor значение AssetTypeActions->GetTypeColor()
230 Иначе
232   Объявляет — FString PackageName;
233   Если (bIsPackageExtension && FPackageName::TryConvertFilenameToLongPackageName(InFilename, PackageName))
236     Записывает в TempAssetName значение FPackageName::GetShortName(PackageName)
237     Записывает в TempAssetPath значение MoveTemp(PackageName)
239   Иначе
241     Записывает в TempAssetName значение FPaths::GetCleanFilename(InFilename)
242     Записывает в TempAssetPath значение InFilename
243     Записывает в TempAssetType значение FText::Format(SSourceControlCommon::GetDefaultUnknownAssetType(), FText::FromString(Extension.ToUpper())).ToString()
244     Записывает в TempAssetTypeName значение TempAssetType
246     Вызывает FPaths::MakePlatformFilename(TempAssetPath)
251 Записывает в OutAssetName значение MoveTemp(TempAssetName)
252 Записывает в OutAssetPath значение MoveTemp(TempAssetPath)
253 Записывает в OutAssetVersePath значение MoveTemp(TempAssetVersePath)
254 Записывает в OutAssetType значение MoveTemp(TempAssetType)
255 Записывает в OutAssetTypeName значение MoveTemp(TempAssetTypeName)
256 Записывает в OutAssetTypeColor значение TempAssetColor
```

<a id="sym-1102612"></a>

## IFileViewTreeItem::SetLastModifiedDateTime

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 264 · function

```
void IFileViewTreeItem::SetLastModifiedDateTime(const FDateTime & Timestamp)
```

AST · строки 264–278

```
266 Если (Timestamp != LastModifiedDateTime)
268   Записывает в LastModifiedDateTime значение Timestamp
269   Если (Timestamp != FDateTime::MinValue())
271     Записывает в LastModifiedTimestampText значение FText::AsDateTime(Timestamp, EDateTimeStyle::Short)
273   Иначе
275     Записывает в LastModifiedTimestampText значение FText::GetEmpty()
```

<a id="sym-1102613"></a>

## FUnsavedAssetsTreeItem::GetDisplayString

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 282 · function

```
FString FUnsavedAssetsTreeItem::GetDisplayString() const
```

AST · строки 282–285

```
284 Возвращает ""
```

<a id="sym-1102614"></a>

## FFileTreeItem::FFileTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 287 · function

```
FFileTreeItem::FFileTreeItem(FSourceControlStateRef InFileState,bool bBeautifyPaths,bool bIsShelvedFile)
```

AST · строки 287–309

```
288 Инициализирует — : IFileViewTreeItem(bIsShelvedFile ? IChangelistTreeItem::ShelvedFile : IChangelistTreeItem::File) , FileState(InFileState) , CheckBoxState(ECheckBoxState::Checked) , MinTimeBetweenUpdate(FTimespan::FromSeconds(5.f)) , LastUpdateTime() , bAssetsUpToDate(false)
297 Если (bBeautifyPaths)
299   Объявляет — FSourceControlAssetDataCache& AssetDataCache = ISourceControlModule::Get().GetAssetDataCache();
300   Записывает в bAssetsUpToDate значение AssetDataCache.GetAssetDataArray(FileState, Assets)
302 Иначе
305   Записывает в bAssetsUpToDate значение true
308 Вызывает RefreshAssetInformation()
```

<a id="sym-1102615"></a>

## FFileTreeItem::GetIconSortingPriority

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 311 · function

```
int32 FFileTreeItem::GetIconSortingPriority() const
```

AST · строки 311–321

```
313 Если (!FileState->IsCurrent())
313   Возвращает 0
314 Если (FileState->IsUnknown())
314   Возвращает 1
315 Если (FileState->IsConflicted())
315   Возвращает 2
316 Если (FileState->IsCheckedOutOther())
316   Возвращает 3
317 Если (FileState->IsCheckedOut())
317   Возвращает 4
318 Если (FileState->IsDeleted())
318   Возвращает 5
319 Если (FileState->IsAdded())
319   Возвращает 6
320 Иначе
320   Возвращает 7
```

<a id="sym-1102616"></a>

## FFileTreeItem::GetCheckedOutBy

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 323 · function

```
const FString & FFileTreeItem::GetCheckedOutBy() const
```

Границы Ctags · строки 323–328

```
325 Вызывает CheckedOutBy.Reset()
326 Вызывает FileState->IsCheckedOutOther(&CheckedOutBy)
327 Возвращает CheckedOutBy
```

<a id="sym-1102617"></a>

## FFileTreeItem::GetCheckedOutByUser

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 330 · function

```
FText FFileTreeItem::GetCheckedOutByUser() const
```

AST · строки 330–333

```
332 Возвращает FText::FromString(GetCheckedOutBy())
```

<a id="sym-1102618"></a>

## FFileTreeItem::GetFileName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 335 · function

```
FText FFileTreeItem::GetFileName() const
```

AST · строки 335–340

```
337 Объявляет — FString Filename = FileState->GetFilename();
338 Вызывает FPaths::MakePlatformFilename(Filename)
339 Возвращает FText::FromString(MoveTemp(Filename))
```

<a id="sym-1102619"></a>

## FFileTreeItem::RefreshAssetInformation

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 342 · function

```
void FFileTreeItem::RefreshAssetInformation()
```

AST · строки 342–351

```
345 Вызывает SSourceControlCommonPrivate::RefreshAssetInformationInternal(Assets.Get(), FileState->GetFilename(), AssetNameStr, AssetPathStr, AssetVersePathStruct, AssetTypeStr, AssetTypeNameStr, AssetTypeColor)
346 Записывает в AssetName значение FText::FromString(AssetNameStr)
347 Записывает в AssetPath значение FText::FromString(AssetPathStr)
348 Записывает в AssetVersePath значение FText::FromString(AssetVersePathStruct.ToString())
349 Записывает в AssetType значение FText::FromString(AssetTypeStr)
350 Записывает в AssetTypeName значение FText::FromString(AssetTypeNameStr)
```

<a id="sym-1102620"></a>

## FFileTreeItem::RefreshVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 353 · function

```
bool FFileTreeItem::RefreshVersePath()
```

AST · строки 353–356

```
355 Возвращает SSourceControlCommonPrivate::RefreshAssetVersePathInternal(Assets.Get(), AssetVersePathStruct)
```

<a id="sym-1102621"></a>

## FFileTreeItem::GetAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 358 · function

```
FText FFileTreeItem::GetAssetName() const
```

AST · строки 358–361

```
360 Возвращает AssetName
```

<a id="sym-1102622"></a>

## FFileTreeItem::GetAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 363 · function

```
FText FFileTreeItem::GetAssetName()
```

AST · строки 363–380

```
365 Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds(FPlatformTime::Seconds());
367 Если ((!bAssetsUpToDate) && ((CurrentTime - LastUpdateTime) > MinTimeBetweenUpdate))
369   Объявляет — FSourceControlAssetDataCache& AssetDataCache = ISourceControlModule::Get().GetAssetDataCache();
370   Записывает в LastUpdateTime значение CurrentTime
372   Если (AssetDataCache.GetAssetDataArray(FileState, Assets))
374     Записывает в bAssetsUpToDate значение true
375     Вызывает RefreshAssetInformation()
379 Возвращает AssetName
```

<a id="sym-1102623"></a>

## FShelvedChangelistTreeItem::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 384 · function

```
FText FShelvedChangelistTreeItem::GetDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_ShelvedFiles", "Shelved Items". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает LOCTEXT("SourceControl_ShelvedFiles", "Shelved Items")
```

<a id="sym-1102624"></a>

## FOfflineFileTreeItem::FOfflineFileTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 391 · function

```
FOfflineFileTreeItem::FOfflineFileTreeItem(const FString & InFilename)
```

AST · строки 391–405

```
392 Инициализирует — : IFileViewTreeItem(IChangelistTreeItem::OfflineFile) , CheckBoxState(ECheckBoxState::Checked) , FilenameStr(InFilename)
397 Объявляет — FString TempFilename = FilenameStr;
398 Вызывает FPaths::MakePlatformFilename(TempFilename)
399 Записывает в Filename значение FText::FromString(MoveTemp(TempFilename))
402 Вызывает USourceControlHelpers::GetAssetData(InFilename, Assets)
404 Вызывает RefreshAssetInformation()
```

<a id="sym-1102625"></a>

## FOfflineFileTreeItem::RefreshAssetInformation

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 407 · function

```
void FOfflineFileTreeItem::RefreshAssetInformation()
```

AST · строки 407–415

```
409 Вызывает SSourceControlCommonPrivate::RefreshAssetInformationInternal(&Assets, FilenameStr, AssetNameStr, AssetPathStr, AssetVersePathStruct, AssetTypeStr, AssetTypeNameStr, AssetTypeColor)
410 Записывает в AssetName значение FText::FromString(AssetNameStr)
411 Записывает в AssetPath значение FText::FromString(AssetPathStr)
412 Записывает в AssetVersePath значение FText::FromString(AssetVersePathStruct.ToString())
413 Записывает в AssetType значение FText::FromString(AssetTypeStr)
414 Записывает в AssetTypeName значение FText::FromString(AssetTypeNameStr)
```

<a id="sym-1102626"></a>

## FOfflineFileTreeItem::RefreshVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 417 · function

```
bool FOfflineFileTreeItem::RefreshVersePath()
```

Возвращает результат SSourceControlCommonPrivate::RefreshAssetVersePathInternal с аргументами &Assets, AssetVersePathStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает SSourceControlCommonPrivate::RefreshAssetVersePathInternal(&Assets, AssetVersePathStruct)
```

<a id="sym-1102627"></a>

## SSourceControlCommon::GetSCCStatusWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 426 · function

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCStatusWidget(FSourceControlStateRef InFileState)
```

AST · строки 426–455

```
428 Объявляет — const float SizeOverride = 16;
430 Возвращает SNew(SOverlay) // Source control state + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(SizeOverride) .HeightOverride(SizeOverride) [ SNew(SImage) .Image_Lambda( [InFileState]() -> const FSlateBrush* { return InFileState->GetIcon().GetIcon(); } ) .ToolTipText_Lambda( [InFileState]() -> FText { return InFileState->GetDisplayTooltip(); } ) ] ]
```

<a id="sym-1102628"></a>

## SSourceControlCommon::GetSCCStatusWidget::__anon084a46d00202

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 443 · function

```
const FSlateBrush * SSourceControlCommon::GetSCCStatusWidget::__anon084a46d00202()
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [InFileState]
444 Возвращает InFileState->GetIcon().GetIcon()
```

<a id="sym-1102629"></a>

## SSourceControlCommon::GetSCCStatusWidget::__anon084a46d00302

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 449 · function

```
FText SSourceControlCommon::GetSCCStatusWidget::__anon084a46d00302()
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [InFileState]
450 Возвращает InFileState->GetDisplayTooltip()
```

<a id="sym-1102630"></a>

## SSourceControlCommon::GetSCCStatusWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 457 · function

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCStatusWidget()
```

AST · строки 457–471

```
459 Объявляет — const float SizeOverride = 16;
461 Возвращает SNew(SOverlay) // Source control state + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SBox) .WidthOverride(SizeOverride) .HeightOverride(SizeOverride) ]
```

<a id="sym-1102631"></a>

## SSourceControlCommon::GetSCCShelveWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 473 · function

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCShelveWidget(bool bIsShelvedFile)
```

AST · строки 473–491

```
475 Если (bIsShelvedFile)
477   Объявляет — const FSlateBrush* IconBrush = FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Shelved");
479   Возвращает SNew(SOverlay) // Source control shelved + SOverlay::Slot() [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("SourceControl_Shelved", "Shelved")) ]
490 Возвращает SNullWidget::NullWidget
```

<a id="sym-1102632"></a>

## SSourceControlCommon::GetSCCShelveWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 493 · function

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCShelveWidget()
```

Возвращает результат GetSCCShelveWidget с аргументами /*bIsShelvedFile=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает GetSCCShelveWidget(/*bIsShelvedFile=*/false)
```

<a id="sym-1102633"></a>

## SSourceControlCommon::GetDefaultAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 498 · function

```
FText SSourceControlCommon::GetDefaultAssetName()
```

Возвращает результат LOCTEXT с аргументами "SourceControl_DefaultAssetName", "Unavailable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает LOCTEXT("SourceControl_DefaultAssetName", "Unavailable")
```

<a id="sym-1102634"></a>

## SSourceControlCommon::GetDefaultAssetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 503 · function

```
FText SSourceControlCommon::GetDefaultAssetType()
```

Возвращает результат LOCTEXT с аргументами "SourceControl_DefaultAssetType", "Unknown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает LOCTEXT("SourceControl_DefaultAssetType", "Unknown")
```

<a id="sym-1102635"></a>

## SSourceControlCommon::GetDefaultUnknownAssetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 508 · function

```
FText SSourceControlCommon::GetDefaultUnknownAssetType()
```

Возвращает результат LOCTEXT с аргументами "SourceControl_FileTypeDefault", "{0} File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает LOCTEXT("SourceControl_FileTypeDefault", "{0} File")
```

<a id="sym-1102636"></a>

## SSourceControlCommon::GetDefaultMultipleAsset

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 513 · function

```
FText SSourceControlCommon::GetDefaultMultipleAsset()
```

Возвращает результат LOCTEXT с аргументами "SourceCOntrol_ManyAssetType", "Multiple Assets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает LOCTEXT("SourceCOntrol_ManyAssetType", "Multiple Assets")
```

<a id="sym-1102637"></a>

## SSourceControlCommon::GetSingleLineChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 518 · function

```
FText SSourceControlCommon::GetSingleLineChangelistDescription(const FText & InFullDescription,ESingleLineFlags Flags)
```

AST · строки 518–548

```
520 Объявляет — FString DescriptionTextAsString = InFullDescription.ToString();
521 Вызывает DescriptionTextAsString.TrimStartAndEndInline()
523 Если ((Flags & ESingleLineFlags::Mask_NewlineBehavior) == ESingleLineFlags::NewlineConvertToSpace)
525   Объявляет — static constexpr TCHAR Replacer = TCHAR(' ');
527   Вызывает Algo::ReplaceIf(DescriptionTextAsString, [](TCHAR C) { return FChar::IsWhitespace(C) && C != Replacer; }, Replacer)
531 Иначе
533   Объявляет — int32 NewlineStartIndex = INDEX_NONE;
534   Вызывает DescriptionTextAsString.FindChar(TCHAR('\n'), NewlineStartIndex)
535   Если (NewlineStartIndex != INDEX_NONE)
537     Вызывает DescriptionTextAsString.LeftInline(NewlineStartIndex)
541   Если (DescriptionTextAsString.EndsWith(TEXT("\r"), ESearchCase::CaseSensitive))
543     Вызывает DescriptionTextAsString.LeftChopInline(1)
547 Возвращает InFullDescription.IsCultureInvariant() ? FText::AsCultureInvariant(DescriptionTextAsString) : FText::FromString(DescriptionTextAsString)
```

<a id="sym-1102638"></a>

## SSourceControlCommon::GetSingleLineChangelistDescription::__anon084a46d00402

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 528 · function

```
SSourceControlCommon::GetSingleLineChangelistDescription::__anon084a46d00402(TCHAR C)
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Возвращает FChar::IsWhitespace(C) && C != Replacer
```

<a id="sym-1102639"></a>

## SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 551 · function

```
void SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(const FText & Message,const TFunction<void ()> & ChangelistTask)
```

AST · строки 551–567

```
557 Если (ISourceControlModule::Get().GetProvider().GetName() == "Perforce")
559   Объявляет — FScopedSlowTask Progress(0.f, Message);
560   Вызывает Progress.MakeDialog()
561   Вызывает ChangelistTask()
563 Иначе
565   Вызывает ChangelistTask()
```

<a id="sym-1102640"></a>

## SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 570 · function

```
void SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(const FText & Message,const TFunction<void ()> & UncontrolledChangelistTask)
```

Передаёт управление ExecuteChangelistOperationWithSlowTaskWrapper с аргументами Message, UncontrolledChangelistTask. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает ExecuteChangelistOperationWithSlowTaskWrapper(Message, UncontrolledChangelistTask)
```

<a id="sym-1102641"></a>

## SSourceControlCommon::ConstructSourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 575 · function

```
TOptional<FNotificationInfo> SSourceControlCommon::ConstructSourceControlOperationNotification(const FText & Message)
```

AST · строки 575–588

```
577 Если (Message.IsEmpty())
579   Возвращает {}
582 Объявляет — FNotificationInfo NotificationInfo(Message);
583 Записывает в NotificationInfo.ExpireDuration значение 6.0f
584 Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
585 Записывает в NotificationInfo.HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
587 Возвращает NotificationInfo
```

<a id="sym-1102642"></a>

## SSourceControlCommon::ConstructSourceControlOperationNotification::__anon084a46d00502

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 584 · function

```
SSourceControlCommon::ConstructSourceControlOperationNotification::__anon084a46d00502()
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — []
584 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-1102643"></a>

## SSourceControlCommon::DisplaySourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 591 · function

```
void SSourceControlCommon::DisplaySourceControlOperationNotification(const FText & Message,SNotificationItem::ECompletionState CompletionState)
```

AST · строки 591–597

```
593 Если (TOptional<FNotificationInfo> NotificationInfo = ConstructSourceControlOperationNotification(Message))
595   Вызывает DisplaySourceControlOperationNotification(NotificationInfo.GetValue(), CompletionState)
```

<a id="sym-1102644"></a>

## SSourceControlCommon::DisplaySourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 599 · function

```
void SSourceControlCommon::DisplaySourceControlOperationNotification(const FNotificationInfo & NotificationInfo,SNotificationItem::ECompletionState CompletionState)
```

AST · строки 599–609

```
601 Если (!NotificationInfo.Text.IsSet())
603   Завершает вызов без значения
606 Вызывает FMessageLog("SourceControl").Message(CompletionState == SNotificationItem::ECompletionState::CS_Fail ? EMessageSeverity::Error : EMessageSeverity::Info, NotificationInfo.Text.Get())
608 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)->SetCompletionState(CompletionState)
```

<a id="sym-1102645"></a>

## SSourceControlCommon::OpenConflictDialog

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.cpp, строка 611 · function

```
bool SSourceControlCommon::OpenConflictDialog(const TArray<FSourceControlStateRef> & InFilesConflicts)
```

AST · строки 611–639

```
613 Объявляет — TSharedPtr<SWindow> Window;
614 Объявляет — TSharedPtr<SSourceControlFileDialog> SourceControlFileDialog;
616 Записывает в Window значение SNew(SWindow) .Title(LOCTEXT("CheckoutPackagesDialogTitle", "Check Out Assets")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(1024.0f, 512.0f)) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(SourceControlFileDialog, SSourceControlFileDialog) .Message(LOCTEXT("CheckoutPackagesDialogMessage", "Conflict detected in the following assets:")) .Warning(LOCTEXT("CheckoutPackagesWarnMessage", "Warning: These assets are locked or not at the head revision. You may lose your changes if you continue, as you will be unable to submit them to revision control.")) .Files(InFilesConflicts) ] ]
634 Вызывает SourceControlFileDialog->SetWindow(Window)
635 Вызывает Window->SetWidgetToFocusOnActivate(SourceControlFileDialog)
636 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
638 Возвращает SourceControlFileDialog->IsProceedButtonPressed()
```

<a id="sym-1102646"></a>

## IChangelistTreeItem::~IChangelistTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 47 · prototype

```
IChangelistTreeItem::~IChangelistTreeItem()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1102647"></a>

## IChangelistTreeItem::GetParent

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 50 · prototype

```
TSharedPtr<IChangelistTreeItem> IChangelistTreeItem::GetParent() const
```

Комментарий исходника

```
Get this item's parent. Can be nullptr for root nodes.
```

<a id="sym-1102648"></a>

## IChangelistTreeItem::GetChildren

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 53 · prototype

```
const TArray<TSharedPtr<IChangelistTreeItem>> & IChangelistTreeItem::GetChildren() const
```

Комментарий исходника

```
Get this item's children, if any. Although we store as weak pointers, they are guaranteed to be valid.
```

<a id="sym-1102649"></a>

## IChangelistTreeItem::GetTreeItemType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 56 · function

```
const TreeItemType IChangelistTreeItem::GetTreeItemType() const
```

AST · строки 56–56

```
56 Возвращает Type
```

<a id="sym-1102650"></a>

## IChangelistTreeItem::AddChild

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 59 · prototype

```
void IChangelistTreeItem::AddChild(TSharedRef<IChangelistTreeItem> Child)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102602)

Комментарий исходника

```
Add a child to this item
```

<a id="sym-1102651"></a>

## IChangelistTreeItem::RemoveChild

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 62 · prototype

```
void IChangelistTreeItem::RemoveChild(const TSharedRef<IChangelistTreeItem> & Child)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102603)

Комментарий исходника

```
Remove a child from this item
```

<a id="sym-1102652"></a>

## IChangelistTreeItem::RemoveAllChildren

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 65 · prototype

```
void IChangelistTreeItem::RemoveAllChildren()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102604)

Комментарий исходника

```
Remove all children from this item.
```

<a id="sym-1102653"></a>

## IChangelistTreeItem::IChangelistTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 75 · function

```
IChangelistTreeItem::IChangelistTreeItem(TreeItemType InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в Type значение InType
```

<a id="sym-1102654"></a>

## IFileViewTreeItem::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 96 · prototype

```
ECheckBoxState IFileViewTreeItem::GetCheckBoxState() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102655"></a>

## IFileViewTreeItem::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 99 · prototype

```
void IFileViewTreeItem::SetCheckBoxState(ECheckBoxState NewState)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102656"></a>

## IFileViewTreeItem::GetIconSortingPriority

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 102 · prototype

```
int32 IFileViewTreeItem::GetIconSortingPriority() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102657"></a>

## IFileViewTreeItem::GetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 105 · prototype

```
const FString & IFileViewTreeItem::GetName() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102658"></a>

## IFileViewTreeItem::GetPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 108 · prototype

```
const FString & IFileViewTreeItem::GetPath() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102659"></a>

## IFileViewTreeItem::GetVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 111 · prototype

```
const UE::Core::FVersePath & IFileViewTreeItem::GetVersePath() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102660"></a>

## IFileViewTreeItem::GetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 114 · prototype

```
const FString & IFileViewTreeItem::GetType() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102661"></a>

## IFileViewTreeItem::GetTypeName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 117 · function

```
const FString & IFileViewTreeItem::GetTypeName() const
```

Границы Ctags · строки 117–117

```
117 Возвращает DefaultStrValue
```

<a id="sym-1102662"></a>

## IFileViewTreeItem::GetCheckedOutBy

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 120 · function

```
const FString & IFileViewTreeItem::GetCheckedOutBy() const
```

Границы Ctags · строки 120–120

```
120 Возвращает DefaultStrValue
```

<a id="sym-1102663"></a>

## IFileViewTreeItem::GetFullPathname

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 123 · prototype

```
const FString & IFileViewTreeItem::GetFullPathname() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102664"></a>

## IFileViewTreeItem::SetLastModifiedDateTime

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 126 · prototype

```
void IFileViewTreeItem::SetLastModifiedDateTime(const FDateTime & Timestamp)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102612)

Комментарий исходника

```
Set the last modified time timestamp.
```

<a id="sym-1102665"></a>

## IFileViewTreeItem::GetLastModifiedDateTime

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 129 · function

```
const FDateTime & IFileViewTreeItem::GetLastModifiedDateTime() const
```

Границы Ctags · строки 129–129

```
129 Возвращает LastModifiedDateTime
```

<a id="sym-1102666"></a>

## IFileViewTreeItem::GetLastModifiedTimestamp

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 132 · function

```
FText IFileViewTreeItem::GetLastModifiedTimestamp() const
```

AST · строки 132–132

```
132 Возвращает LastModifiedTimestampText
```

<a id="sym-1102667"></a>

## IFileViewTreeItem::RefreshVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 134 · prototype

```
bool IFileViewTreeItem::RefreshVersePath()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1102668"></a>

## IFileViewTreeItem::IFileViewTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 141 · function

```
IFileViewTreeItem::IFileViewTreeItem(TreeItemType InType)
```

AST · строки 141–141

```
141 Инициализирует — : IChangelistTreeItem(InType)
141 Пустое тело функции.
```

<a id="sym-1102669"></a>

## FShelvedChangelistTreeItem::FShelvedChangelistTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 156 · function

```
FShelvedChangelistTreeItem::FShelvedChangelistTreeItem()
```

AST · строки 156–156

```
156 Инициализирует — : IChangelistTreeItem(IChangelistTreeItem::ShelvedChangelist)
156 Пустое тело функции.
```

<a id="sym-1102670"></a>

## FShelvedChangelistTreeItem::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 157 · prototype

```
FText FShelvedChangelistTreeItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102623)

<a id="sym-1102671"></a>

## FChangelistTreeItem::FChangelistTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 164 · function

```
FChangelistTreeItem::FChangelistTreeItem(TSharedRef<ISourceControlChangelistState> InChangelistState)
```

AST · строки 164–168

```
165 Инициализирует — : IChangelistTreeItem(IChangelistTreeItem::Changelist) , ChangelistState(MoveTemp(InChangelistState))
167 Пустое тело функции.
```

<a id="sym-1102672"></a>

## FChangelistTreeItem::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 170 · function

```
FText FChangelistTreeItem::GetDisplayText() const
```

Возвращает результат ChangelistState->GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает ChangelistState->GetDisplayText()
```

<a id="sym-1102673"></a>

## FChangelistTreeItem::GetDescriptionText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 175 · function

```
FText FChangelistTreeItem::GetDescriptionText() const
```

Возвращает результат ChangelistState->GetDescriptionText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает ChangelistState->GetDescriptionText()
```

<a id="sym-1102674"></a>

## FChangelistTreeItem::GetFileCount

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 180 · function

```
int32 FChangelistTreeItem::GetFileCount() const
```

Возвращает результат ChangelistState->GetFilesStatesNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает ChangelistState->GetFilesStatesNum()
```

<a id="sym-1102675"></a>

## FChangelistTreeItem::GetShelvedFileCount

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 185 · function

```
int32 FChangelistTreeItem::GetShelvedFileCount() const
```

Возвращает результат ChangelistState->GetShelvedFilesStatesNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает ChangelistState->GetShelvedFilesStatesNum()
```

<a id="sym-1102676"></a>

## FUncontrolledChangelistTreeItem::FUncontrolledChangelistTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 198 · function

```
FUncontrolledChangelistTreeItem::FUncontrolledChangelistTreeItem(FUncontrolledChangelistStateRef InUncontrolledChangelistState)
```

AST · строки 198–202

```
199 Инициализирует — : IChangelistTreeItem(IChangelistTreeItem::UncontrolledChangelist) , UncontrolledChangelistState(InUncontrolledChangelistState)
201 Пустое тело функции.
```

<a id="sym-1102677"></a>

## FUncontrolledChangelistTreeItem::GetDisplayText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 204 · function

```
FText FUncontrolledChangelistTreeItem::GetDisplayText() const
```

Возвращает результат UncontrolledChangelistState->GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает UncontrolledChangelistState->GetDisplayText()
```

<a id="sym-1102678"></a>

## FUncontrolledChangelistTreeItem::GetDescriptionText

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 209 · function

```
FText FUncontrolledChangelistTreeItem::GetDescriptionText() const
```

Возвращает результат UncontrolledChangelistState->GetDescriptionText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает UncontrolledChangelistState->GetDescriptionText()
```

<a id="sym-1102679"></a>

## FUncontrolledChangelistTreeItem::GetFileCount

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 214 · function

```
int32 FUncontrolledChangelistTreeItem::GetFileCount() const
```

Возвращает результат UncontrolledChangelistState->GetFileCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает UncontrolledChangelistState->GetFileCount()
```

<a id="sym-1102680"></a>

## FUnsavedAssetsTreeItem::FUnsavedAssetsTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 225 · function

```
FUnsavedAssetsTreeItem::FUnsavedAssetsTreeItem()
```

AST · строки 225–228

```
226 Инициализирует — : IChangelistTreeItem(IChangelistTreeItem::UnsavedAssets)
227 Пустое тело функции.
```

<a id="sym-1102681"></a>

## FUnsavedAssetsTreeItem::GetDisplayString

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 230 · prototype

```
FString FUnsavedAssetsTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102613)

<a id="sym-1102682"></a>

## FFileTreeItem::FFileTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 236 · prototype

```
FFileTreeItem::FFileTreeItem(FSourceControlStateRef InFileState,bool bBeautifyPaths=true,bool bIsShelvedFile=false)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102614)

<a id="sym-1102683"></a>

## FFileTreeItem::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 238 · function

```
ECheckBoxState FFileTreeItem::GetCheckBoxState() const
```

AST · строки 238–238

```
238 Возвращает CheckBoxState
```

<a id="sym-1102684"></a>

## FFileTreeItem::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 239 · function

```
void FFileTreeItem::SetCheckBoxState(ECheckBoxState NewState)
```

Выполняет присваивание CheckBoxState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–239

```
239 Записывает в CheckBoxState значение NewState
```

<a id="sym-1102685"></a>

## FFileTreeItem::GetIconSortingPriority

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 240 · prototype

```
int32 FFileTreeItem::GetIconSortingPriority() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102615)

<a id="sym-1102686"></a>

## FFileTreeItem::GetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 241 · function

```
const FString & FFileTreeItem::GetName() const
```

Границы Ctags · строки 241–241

```
241 Возвращает AssetNameStr
```

<a id="sym-1102687"></a>

## FFileTreeItem::GetPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 242 · function

```
const FString & FFileTreeItem::GetPath() const
```

Границы Ctags · строки 242–242

```
242 Возвращает AssetPathStr
```

<a id="sym-1102688"></a>

## FFileTreeItem::GetVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 243 · function

```
const UE::Core::FVersePath & FFileTreeItem::GetVersePath() const
```

Границы Ctags · строки 243–243

```
243 Возвращает AssetVersePathStruct
```

<a id="sym-1102689"></a>

## FFileTreeItem::GetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 244 · function

```
const FString & FFileTreeItem::GetType() const
```

Границы Ctags · строки 244–244

```
244 Возвращает AssetTypeStr
```

<a id="sym-1102690"></a>

## FFileTreeItem::GetTypeName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 245 · function

```
const FString & FFileTreeItem::GetTypeName() const
```

Границы Ctags · строки 245–245

```
245 Возвращает AssetTypeNameStr
```

<a id="sym-1102691"></a>

## FFileTreeItem::GetFullPathname

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 246 · function

```
const FString & FFileTreeItem::GetFullPathname() const
```

Возвращает результат FileState->GetFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–246

```
246 Возвращает FileState->GetFilename()
```

<a id="sym-1102692"></a>

## FFileTreeItem::GetCheckedOutBy

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 247 · prototype

```
const FString & FFileTreeItem::GetCheckedOutBy() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102616)

<a id="sym-1102693"></a>

## FFileTreeItem::RefreshVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 249 · prototype

```
bool FFileTreeItem::RefreshVersePath()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102620)

<a id="sym-1102694"></a>

## FFileTreeItem::RefreshAssetInformation

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 252 · prototype

```
void FFileTreeItem::RefreshAssetInformation()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102619)

Комментарий исходника

```
Updates informations based on AssetData
```

<a id="sym-1102695"></a>

## FFileTreeItem::GetAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 255 · prototype

```
FText FFileTreeItem::GetAssetName()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102622)

Комментарий исходника

```
Returns the asset name of the item. This might update the asset names from the asset registry.
```

<a id="sym-1102696"></a>

## FFileTreeItem::GetAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 258 · prototype

```
FText FFileTreeItem::GetAssetName() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102621)

Комментарий исходника

```
Returns the asset name. This returns the currently cached asset name.
```

<a id="sym-1102697"></a>

## FFileTreeItem::GetAssetPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 261 · function

```
FText FFileTreeItem::GetAssetPath() const
```

AST · строки 261–261

```
261 Возвращает AssetPath
```

<a id="sym-1102698"></a>

## FFileTreeItem::GetAssetVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 264 · function

```
FText FFileTreeItem::GetAssetVersePath() const
```

AST · строки 264–264

```
264 Возвращает AssetVersePath
```

<a id="sym-1102699"></a>

## FFileTreeItem::GetAssetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 267 · function

```
FText FFileTreeItem::GetAssetType() const
```

AST · строки 267–267

```
267 Возвращает AssetType
```

<a id="sym-1102700"></a>

## FFileTreeItem::GetAssetTypeName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 270 · function

```
FText FFileTreeItem::GetAssetTypeName() const
```

AST · строки 270–270

```
270 Возвращает AssetTypeName
```

<a id="sym-1102701"></a>

## FFileTreeItem::GetAssetTypeColor

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 273 · function

```
FSlateColor FFileTreeItem::GetAssetTypeColor() const
```

Возвращает результат FSlateColor с аргументами AssetTypeColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает FSlateColor(AssetTypeColor)
```

<a id="sym-1102702"></a>

## FFileTreeItem::GetCheckedOutByUser

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 276 · prototype

```
FText FFileTreeItem::GetCheckedOutByUser() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102617)

Комментарий исходника

```
Returns the user that checked out the file/asset (if any).
```

<a id="sym-1102703"></a>

## FFileTreeItem::GetFileName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 279 · prototype

```
FText FFileTreeItem::GetFileName() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102618)

Комментарий исходника

```
Returns the file name of the item in source control
```

<a id="sym-1102704"></a>

## FFileTreeItem::NeedsAdding

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 282 · function

```
bool FFileTreeItem::NeedsAdding() const
```

AST · строки 282–282

```
282 Возвращает !FileState->IsSourceControlled()
```

<a id="sym-1102705"></a>

## FFileTreeItem::CanCheckIn

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 285 · function

```
bool FFileTreeItem::CanCheckIn() const
```

AST · строки 285–285

```
285 Возвращает FileState->CanCheckIn() || FileState->IsDeleted()
```

<a id="sym-1102706"></a>

## FFileTreeItem::IsEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 288 · function

```
bool FFileTreeItem::IsEnabled() const
```

AST · строки 288–288

```
288 Возвращает !FileState->IsConflicted() && FileState->IsCurrent()
```

<a id="sym-1102707"></a>

## FFileTreeItem::CanDiff

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 291 · function

```
bool FFileTreeItem::CanDiff() const
```

AST · строки 291–291

```
291 Возвращает FileState->IsSourceControlled() && !FileState->IsAdded() && !FileState->IsDeleted()
```

<a id="sym-1102708"></a>

## FFileTreeItem::CanRevert

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 294 · function

```
bool FFileTreeItem::CanRevert() const
```

AST · строки 294–294

```
294 Возвращает FileState->IsSourceControlled() && FileState->CanRevert()
```

<a id="sym-1102709"></a>

## FFileTreeItem::GetAssetData

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 296 · function

```
const FAssetDataArrayPtr & FFileTreeItem::GetAssetData() const
```

Границы Ctags · строки 296–299

```
298 Возвращает Assets
```

<a id="sym-1102710"></a>

## FFileTreeItem::IsShelved

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 301 · function

```
bool FFileTreeItem::IsShelved() const
```

AST · строки 301–301

```
301 Возвращает GetTreeItemType() == IChangelistTreeItem::ShelvedFile
```

<a id="sym-1102711"></a>

## FShelvedFileTreeItem::FShelvedFileTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 353 · function

```
FShelvedFileTreeItem::FShelvedFileTreeItem(FSourceControlStateRef InFileState,bool bBeautifyPaths=true)
```

AST · строки 353–356

```
354 Инициализирует — : FFileTreeItem(InFileState, bBeautifyPaths,/*bIsShelved=*/true)
355 Пустое тело функции.
```

<a id="sym-1102712"></a>

## FOfflineFileTreeItem::FOfflineFileTreeItem

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 362 · prototype

```
FOfflineFileTreeItem::FOfflineFileTreeItem(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102624)

<a id="sym-1102713"></a>

## FOfflineFileTreeItem::RefreshAssetInformation

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 364 · prototype

```
void FOfflineFileTreeItem::RefreshAssetInformation()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102625)

<a id="sym-1102714"></a>

## FOfflineFileTreeItem::GetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 367 · function

```
ECheckBoxState FOfflineFileTreeItem::GetCheckBoxState() const
```

AST · строки 367–367

```
367 Возвращает CheckBoxState
```

<a id="sym-1102715"></a>

## FOfflineFileTreeItem::SetCheckBoxState

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 368 · function

```
void FOfflineFileTreeItem::SetCheckBoxState(ECheckBoxState NewState)
```

Выполняет присваивание CheckBoxState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–368

```
368 Записывает в CheckBoxState значение NewState
```

<a id="sym-1102716"></a>

## FOfflineFileTreeItem::GetIconSortingPriority

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 369 · function

```
int32 FOfflineFileTreeItem::GetIconSortingPriority() const
```

AST · строки 369–369

```
369 Возвращает 0
```

<a id="sym-1102717"></a>

## FOfflineFileTreeItem::GetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 370 · function

```
const FString & FOfflineFileTreeItem::GetName() const
```

Границы Ctags · строки 370–370

```
370 Возвращает AssetNameStr
```

<a id="sym-1102718"></a>

## FOfflineFileTreeItem::GetPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 371 · function

```
const FString & FOfflineFileTreeItem::GetPath() const
```

Границы Ctags · строки 371–371

```
371 Возвращает AssetPathStr
```

<a id="sym-1102719"></a>

## FOfflineFileTreeItem::GetVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 372 · function

```
const UE::Core::FVersePath & FOfflineFileTreeItem::GetVersePath() const
```

Границы Ctags · строки 372–372

```
372 Возвращает AssetVersePathStruct
```

<a id="sym-1102720"></a>

## FOfflineFileTreeItem::GetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 373 · function

```
const FString & FOfflineFileTreeItem::GetType() const
```

Границы Ctags · строки 373–373

```
373 Возвращает AssetTypeStr
```

<a id="sym-1102721"></a>

## FOfflineFileTreeItem::GetFullPathname

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 374 · function

```
const FString & FOfflineFileTreeItem::GetFullPathname() const
```

Границы Ctags · строки 374–374

```
374 Возвращает FilenameStr
```

<a id="sym-1102722"></a>

## FOfflineFileTreeItem::RefreshVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 376 · prototype

```
bool FOfflineFileTreeItem::RefreshVersePath()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102626)

<a id="sym-1102723"></a>

## FOfflineFileTreeItem::GetDisplayFilename

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 378 · function

```
const FText & FOfflineFileTreeItem::GetDisplayFilename() const
```

Границы Ctags · строки 378–378

```
378 Возвращает Filename
```

<a id="sym-1102724"></a>

## FOfflineFileTreeItem::GetDisplayName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 379 · function

```
const FText & FOfflineFileTreeItem::GetDisplayName() const
```

Границы Ctags · строки 379–379

```
379 Возвращает AssetName
```

<a id="sym-1102725"></a>

## FOfflineFileTreeItem::GetDisplayPath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 380 · function

```
const FText & FOfflineFileTreeItem::GetDisplayPath() const
```

Границы Ctags · строки 380–380

```
380 Возвращает AssetPath
```

<a id="sym-1102726"></a>

## FOfflineFileTreeItem::GetDisplayVersePath

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 381 · function

```
const FText & FOfflineFileTreeItem::GetDisplayVersePath() const
```

Границы Ctags · строки 381–381

```
381 Возвращает AssetVersePath
```

<a id="sym-1102727"></a>

## FOfflineFileTreeItem::GetDisplayType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 382 · function

```
const FText & FOfflineFileTreeItem::GetDisplayType() const
```

Границы Ctags · строки 382–382

```
382 Возвращает AssetType
```

<a id="sym-1102728"></a>

## FOfflineFileTreeItem::GetDisplayColor

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 383 · function

```
const FColor & FOfflineFileTreeItem::GetDisplayColor() const
```

Границы Ctags · строки 383–383

```
383 Возвращает AssetTypeColor
```

<a id="sym-1102729"></a>

## SSourceControlCommon::GetSCCStatusWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 406 · prototype

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCStatusWidget(FSourceControlStateRef InFileState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102627)

<a id="sym-1102730"></a>

## SSourceControlCommon::GetSCCStatusWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 407 · prototype

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCStatusWidget()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102630)

<a id="sym-1102731"></a>

## SSourceControlCommon::GetSCCShelveWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 408 · prototype

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCShelveWidget(bool bIsShelvedFile)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102631)

<a id="sym-1102732"></a>

## SSourceControlCommon::GetSCCShelveWidget

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 409 · prototype

```
TSharedRef<SWidget> SSourceControlCommon::GetSCCShelveWidget()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102632)

<a id="sym-1102733"></a>

## SSourceControlCommon::GetDefaultAssetName

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 410 · prototype

```
FText SSourceControlCommon::GetDefaultAssetName()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102633)

<a id="sym-1102734"></a>

## SSourceControlCommon::GetDefaultAssetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 411 · prototype

```
FText SSourceControlCommon::GetDefaultAssetType()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102634)

<a id="sym-1102735"></a>

## SSourceControlCommon::GetDefaultUnknownAssetType

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 412 · prototype

```
FText SSourceControlCommon::GetDefaultUnknownAssetType()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102635)

<a id="sym-1102736"></a>

## SSourceControlCommon::GetDefaultMultipleAsset

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 413 · prototype

```
FText SSourceControlCommon::GetDefaultMultipleAsset()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102636)

<a id="sym-1102737"></a>

## SSourceControlCommon::ENUM_CLASS_FLAGS

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 421 · prototype

```
SSourceControlCommon::ENUM_CLASS_FLAGS(ESingleLineFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1102738"></a>

## SSourceControlCommon::GetSingleLineChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 425 · prototype

```
FText SSourceControlCommon::GetSingleLineChangelistDescription(const FText & InFullDescription,ESingleLineFlags Flags=ESingleLineFlags::NewlineTerminates)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102637)

Комментарий исходника

```
returns the first non-whitespace line, or an empty FText if InFullDescription is empty or only whitespace
```

<a id="sym-1102739"></a>

## SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 427 · prototype

```
void SSourceControlCommon::ExecuteChangelistOperationWithSlowTaskWrapper(const FText & Message,const TFunction<void ()> & ChangelistTask)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102639)

<a id="sym-1102740"></a>

## SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 428 · prototype

```
void SSourceControlCommon::ExecuteUncontrolledChangelistOperationWithSlowTaskWrapper(const FText & Message,const TFunction<void ()> & UncontrolledChangelistTask)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102640)

<a id="sym-1102741"></a>

## SSourceControlCommon::DisplaySourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 430 · prototype

```
void SSourceControlCommon::DisplaySourceControlOperationNotification(const FText & Message,SNotificationItem::ECompletionState CompletionState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102643)

<a id="sym-1102742"></a>

## SSourceControlCommon::DisplaySourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 431 · prototype

```
void SSourceControlCommon::DisplaySourceControlOperationNotification(const FNotificationInfo & NotificationInfo,SNotificationItem::ECompletionState CompletionState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102644)

<a id="sym-1102743"></a>

## SSourceControlCommon::ConstructSourceControlOperationNotification

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 432 · prototype

```
TOptional<FNotificationInfo> SSourceControlCommon::ConstructSourceControlOperationNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102641)

<a id="sym-1102744"></a>

## SSourceControlCommon::OpenConflictDialog

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 434 · prototype

```
bool SSourceControlCommon::OpenConflictDialog(const TArray<FSourceControlStateRef> & InFilesConflicts)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102645)

<a id="sym-1102745"></a>

## FSCCFileDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 441 · prototype

```
FSCCFileDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSCCFileDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1102746"></a>

## FSCCFileDragDropOp::GetDefaultDecorator

Source/Editor/SourceControlWindows/Private/SSourceControlCommon.h, строка 445 · function

```
TSharedPtr<SWidget> FSCCFileDragDropOp::GetDefaultDecorator() const
```

AST · строки 445–455

```
448 Если (!OfflineFiles.IsEmpty())
450   Возвращает SSourceControlCommon::GetSCCStatusWidget()
453 Объявляет — FSourceControlStateRef FileState = Files.IsEmpty() ? UncontrolledFiles[0] : Files[0];
454 Возвращает SSourceControlCommon::GetSCCStatusWidget(MoveTemp(FileState))
```

<a id="sym-1102747"></a>

## SSourceControlDescriptionWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 37 · function

```
void SSourceControlDescriptionWidget::Construct(const FArguments & InArgs)
```

AST · строки 37–120

```
39 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
40 Записывает в Items значение InArgs._Items
42 Объявляет — const bool bHasItems = (Items && Items->Num() > 0);
43 Объявляет — const bool bShowSelectionDropDown = bHasItems;
44 Объявляет — const bool bDescriptionCanBeEdited = (!bHasItems || (*Items)[0].bCanEditDescription);
46 Записывает в CurrentlySelectedItemIndex значение 0
48 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(16) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(InArgs._Label) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(SComboButton) .Visibility(bShowSelectionDropDown ? EVisibility::Visible : EVisibility::Hidden) .OnGetMenuContent(this, &SSourceControlDescriptionWidget::GetSelectionContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SSourceControlDescriptionWidget::GetSelectedItemTitle) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(16, 0, 16, 16)) [ SAssignNew(TextBox, SMultiLineEditableTextBox) .SelectAllTextWhenFocused(bDescriptionCanBeEdited) .IsReadOnly(!bDescriptionCanBeEdited) .AutoWrapText(true) .Text(InArgs._Text) ] + SVerticalBox::Slot() .AutoHeight() .Padding(16) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("SourceControl.Description", "OKButton", "Ok") ) .OnClicked(this, &SSourceControlDescriptionWidget::OKClicked) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("SourceControl.Description", "CancelButton", "Cancel") ) .OnClicked(this, &SSourceControlDescriptionWidget::CancelClicked) ] ] ] ]
119 Вызывает ParentWindow.Pin()->SetWidgetToFocusOnActivate(TextBox)
```

<a id="sym-1102748"></a>

## SSourceControlDescriptionWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 122 · function

```
FReply SSourceControlDescriptionWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 122–131

```
125 Если (InKeyEvent.GetKey() == EKeys::Escape)
127   Возвращает CancelClicked()
130 Возвращает FReply::Unhandled()
```

<a id="sym-1102749"></a>

## SSourceControlDescriptionWidget::OKClicked

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 133 · function

```
FReply SSourceControlDescriptionWidget::OKClicked()
```

AST · строки 133–139

```
135 Записывает в bResult значение true
136 Вызывает ParentWindow.Pin()->RequestDestroyWindow()
138 Возвращает FReply::Handled()
```

<a id="sym-1102750"></a>

## SSourceControlDescriptionWidget::CancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 142 · function

```
FReply SSourceControlDescriptionWidget::CancelClicked()
```

AST · строки 142–148

```
144 Записывает в bResult значение false
145 Вызывает ParentWindow.Pin()->RequestDestroyWindow()
147 Возвращает FReply::Handled()
```

<a id="sym-1102751"></a>

## SSourceControlDescriptionWidget::GetDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 150 · function

```
FText SSourceControlDescriptionWidget::GetDescription() const
```

Возвращает результат TextBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает TextBox->GetText()
```

<a id="sym-1102752"></a>

## GetTitleAndShortDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 155 · function

```
FText GetTitleAndShortDescription(const FText & InTitle,const FText & InDescription)
```

AST · строки 155–181

```
157 Если (InDescription.IsEmptyOrWhitespace())
159   Возвращает InTitle
161 Иначе
163   Объявляет — FString TrimmedDescription = InDescription.ToString();
165   Объявляет — const int32 TrimmedMaxLen = 50;
166   Если (TrimmedDescription.Len() > TrimmedMaxLen)
168     Записывает в TrimmedDescription значение TrimmedDescription.Left(TrimmedMaxLen)
169     Обновляет TrimmedDescription операцией += с TEXT("...")
172   Вызывает TrimmedDescription.ReplaceInline(TEXT("\r"), TEXT(""))
173   Вызывает TrimmedDescription.ReplaceInline(TEXT("\n"), TEXT(" "))
175   Объявляет — FString TitleAndShortDescription = InTitle.ToString();
176   Обновляет TitleAndShortDescription операцией += с TEXT(": ")
177   Обновляет TitleAndShortDescription операцией += с TrimmedDescription
179   Возвращает FText::FromString(TitleAndShortDescription)
```

<a id="sym-1102753"></a>

## SSourceControlDescriptionWidget::GetSelectedItemTitle

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 183 · function

```
FText SSourceControlDescriptionWidget::GetSelectedItemTitle() const
```

AST · строки 183–194

```
185 Если (CurrentlySelectedItemIndex >= 0 && Items && CurrentlySelectedItemIndex < Items->Num())
187   Объявляет — const SSourceControlDescriptionItem& Item = (*Items)[CurrentlySelectedItemIndex];
188   Возвращает GetTitleAndShortDescription(Item.Title, Item.Description)
190 Иначе
192   Возвращает LOCTEXT("SourceControlDescription_InvalidItemTitle", "Invalid")
```

<a id="sym-1102754"></a>

## SSourceControlDescriptionWidget::GetSelectionContent

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 196 · function

```
TSharedRef<SWidget> SSourceControlDescriptionWidget::GetSelectionContent()
```

AST · строки 196–229

```
198 Если (!Items || Items->Num() == 0)
200   Возвращает SNullWidget::NullWidget
203 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
205 Цикл — for(int32 ItemIndex = 0; ItemIndex < Items->Num(); ++ItemIndex)
207   Объявляет — const SSourceControlDescriptionItem& Item = (*Items)[ItemIndex];
209   Вызывает MenuBuilder.AddMenuEntry( GetTitleAndShortDescription(Item.Title, Item.Description), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ItemIndex, &Item]() { TextBox->SetIsReadOnly(!Item.bCanEditDescription); TextBox->SetText(Item.Description); if (Item.bCanEditDescription) { TextBox->SelectAllText(); } CurrentlySelectedItemIndex = ItemIndex; })), NAME_None )
228 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1102755"></a>

## SSourceControlDescriptionWidget::GetSelectionContent::__anon595efbcb0102

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 214 · function

```
SSourceControlDescriptionWidget::GetSelectionContent::__anon595efbcb0102()
```

Лямбда AST · строки 214–223

```
214 Захват лямбды — [this, ItemIndex, &Item]
215 Вызывает TextBox->SetIsReadOnly(!Item.bCanEditDescription)
216 Вызывает TextBox->SetText(Item.Description)
217 Если (Item.bCanEditDescription)
219   Вызывает TextBox->SelectAllText()
222 Записывает в CurrentlySelectedItemIndex значение ItemIndex
```

<a id="sym-1102756"></a>

## GetChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 231 · function

```
bool GetChangelistDescription(const TSharedPtr<SWidget> & ParentWidget,const FText & InWindowTitle,const FText & InLabel,FText & OutDescription)
```

AST · строки 231–266

```
237 Объявляет — FText InitialDescription = OutDescription;
238 Если (InitialDescription.IsEmpty())
240   Записывает в InitialDescription значение LOCTEXT("SourceControl.NewDescription", "<enter description here>")
243 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(InWindowTitle) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 400)) .SupportsMaximize(true) .SupportsMinimize(false);
250 Объявляет — TSharedRef<SSourceControlDescriptionWidget> SourceControlWidget = SNew(SSourceControlDescriptionWidget) .ParentWindow(NewWindow) .Label(InLabel) .Text(InitialDescription);
256 Вызывает NewWindow->SetContent(SourceControlWidget)
258 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, ParentWidget)
260 Если (SourceControlWidget->GetResult())
262   Записывает в OutDescription значение SourceControlWidget->GetDescription()
265 Возвращает SourceControlWidget->GetResult()
```

<a id="sym-1102757"></a>

## PickChangelistOrNewWithDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.cpp, строка 268 · function

```
bool PickChangelistOrNewWithDescription(const TSharedPtr<SWidget> & ParentWidget,const FText & InWindowTitle,const FText & InLabel,const TArray<SSourceControlDescriptionItem> & Items,int32 & OutPickedIndex,FText & OutDescription)
```

AST · строки 268–306

```
276 Если (Items.Num() == 0)
278   Возвращает false
281 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(InWindowTitle) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 400)) .SupportsMaximize(true) .SupportsMinimize(false);
288 Объявляет — TSharedRef<SSourceControlDescriptionWidget> SourceControlWidget = SNew(SSourceControlDescriptionWidget) .ParentWindow(NewWindow) .Label(InLabel) .Text(Items[0].Description) .Items(&Items);
295 Вызывает NewWindow->SetContent(SourceControlWidget)
297 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, ParentWidget)
299 Если (SourceControlWidget->GetResult())
301   Записывает в OutPickedIndex значение SourceControlWidget->GetSelectedItemIndex()
302   Записывает в OutDescription значение SourceControlWidget->GetDescription()
305 Возвращает SourceControlWidget->GetResult()
```

<a id="sym-1102758"></a>

## SSourceControlDescriptionItem::SSourceControlDescriptionItem

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 22 · function

```
SSourceControlDescriptionItem::SSourceControlDescriptionItem(const FText & InTitle,const FText & InDescription,bool bInCanEditDescription)
```

AST · строки 22–24

```
23 Инициализирует — : Title(InTitle), Description(InDescription), bCanEditDescription(bInCanEditDescription)
24 Пустое тело функции.
```

<a id="sym-1102759"></a>

## SSourceControlDescriptionWidget::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 34 · function

```
SSourceControlDescriptionWidget::SLATE_BEGIN_ARGS(SSourceControlDescriptionWidget)
```

AST · строки 34–39

```
35 Инициализирует — : _ParentWindow() , _Label() , _Text() , _Items()
39 Пустое тело функции.
```

<a id="sym-1102760"></a>

## SSourceControlDescriptionWidget::SLATE_ATTRIBUTE

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 41 · prototype

```
SSourceControlDescriptionWidget::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1102761"></a>

## SSourceControlDescriptionWidget::GetResult

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 52 · function

```
bool SSourceControlDescriptionWidget::GetResult() const
```

AST · строки 52–52

```
52 Возвращает bResult
```

<a id="sym-1102762"></a>

## SSourceControlDescriptionWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 55 · prototype

```
FReply SSourceControlDescriptionWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102748)

Комментарий исходника

```
Used to intercept Escape key press, and interpret it as cancel
```

<a id="sym-1102763"></a>

## SSourceControlDescriptionWidget::GetDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 58 · prototype

```
FText SSourceControlDescriptionWidget::GetDescription() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102751)

Комментарий исходника

```
Returns the text currently in the edit box
```

<a id="sym-1102764"></a>

## SSourceControlDescriptionWidget::GetSelectedItemIndex

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 61 · function

```
int32 SSourceControlDescriptionWidget::GetSelectedItemIndex() const
```

AST · строки 61–61

```
61 Возвращает CurrentlySelectedItemIndex
```

<a id="sym-1102765"></a>

## SSourceControlDescriptionWidget::OKClicked

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 65 · prototype

```
FReply SSourceControlDescriptionWidget::OKClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102749)

Комментарий исходника

```
Called when the settings of the dialog are to be accepted
```

<a id="sym-1102766"></a>

## SSourceControlDescriptionWidget::CancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 68 · prototype

```
FReply SSourceControlDescriptionWidget::CancelClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102750)

Комментарий исходника

```
Called when the settings of the dialog are to be ignored
```

<a id="sym-1102767"></a>

## SSourceControlDescriptionWidget::GetSelectionContent

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 71 · prototype

```
TSharedRef<SWidget> SSourceControlDescriptionWidget::GetSelectionContent()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102754)

Комментарий исходника

```
Called to populate the dropdown
```

<a id="sym-1102768"></a>

## SSourceControlDescriptionWidget::GetSelectedItemTitle

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 74 · prototype

```
FText SSourceControlDescriptionWidget::GetSelectedItemTitle() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102753)

Комментарий исходника

```
Returns title of currently selected item
```

<a id="sym-1102769"></a>

## GetChangelistDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 88 · prototype

```
bool GetChangelistDescription(const TSharedPtr<SWidget> & ParentWidget,const FText & InWindowTitle,const FText & InLabel,FText & OutDescription)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102756)

<a id="sym-1102770"></a>

## PickChangelistOrNewWithDescription

Source/Editor/SourceControlWindows/Private/SSourceControlDescription.h, строка 94 · prototype

```
bool PickChangelistOrNewWithDescription(const TSharedPtr<SWidget> & ParentWidget,const FText & InWindowTitle,const FText & InLabel,const TArray<SSourceControlDescriptionItem> & Items,int32 & OutPickedIndex,FText & OutDescription)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102757)

<a id="sym-1102771"></a>

## SSourceControlFileDialog::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 20 · function

```
void SSourceControlFileDialog::Construct(const FArguments & InArgs)
```

AST · строки 20–150

```
22 Записывает в SortByColumn значение SourceControlFileViewColumn::Name::Id()
24 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
26 Вызывает Reset()
27 Вызывает SetMessage(InArgs._Message)
28 Вызывает SetWarning(InArgs._Warning)
29 Вызывает SetFiles(InArgs._Files)
31 Записывает в FileTreeView значение SNew(STreeView<FChangelistTreeItemPtr>) .TreeItemsSource(&FileTreeNodes) .OnGenerateRow(this, &SSourceControlFileDialog::OnGenerateRow) .OnGetChildren(this, &SSourceControlFileDialog::OnGetFileChildren) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SourceControlFileViewColumn::Icon::Id()) .DefaultTooltip(SourceControlFileViewColumn::Icon::GetToolTipText()) .FillSized(18) .HeaderContentPadding(FMargin(0.0f)) .SortMode(this, &SSourceControlFileDialog::GetColumnSortMode, SourceControlFileViewColumn::Icon::Id()) .OnSort(this, &SSourceControlFileDialog::OnColumnSortModeChanged) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.0f, 0.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSourceControlFileDialog::GetIconColumnContentVisibility) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.ChangelistsTab")) ] ] ] + SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(SourceControlFileViewColumn::Name::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .FillWidth(0.2f) .SortMode(this, &SSourceControlFileDialog::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlFileDialog::OnColumnSortModeChanged) + SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(SourceControlFileViewColumn::Path::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .FillWidth(0.6f) .SortMode(this, &SSourceControlFileDialog::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlFileDialog::OnColumnSortModeChanged) + SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .FillWidth(0.2f) .SortMode(this, &SSourceControlFileDialog::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlFileDialog::OnColumnSortModeChanged) )
85 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.1) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(this, &SSourceControlFileDialog::GetMessage) .AutoWrapText(true) ] + SVerticalBox::Slot() .FillHeight(0.8) [ SNew(SScrollBorder, FileTreeView.ToSharedRef()) [ FileTreeView.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(0, 16.0f, 0, 0) .AutoHeight() [ SNew(SWarningOrErrorBox) .Visibility(this, &SSourceControlFileDialog::GetWarningVisibility) .Message(this, &SSourceControlFileDialog::GetWarning) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0) [ SAssignNew(ProceedButton, SButton) .ButtonStyle(&FAppStyle::Get(), "PrimaryButton") .TextStyle(&FAppStyle::Get(), "PrimaryButtonText") .Text(LOCTEXT("Proceed", "Proceed")) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .OnClicked(this, &SSourceControlFileDialog::OnProceedClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0) [ SAssignNew(CancelButton, SButton) .ButtonStyle(&FAppStyle::Get(), "Button") .TextStyle(&FAppStyle::Get(), "ButtonText") .Text(LOCTEXT("Cancel", "Cancel")) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .OnClicked(this, &SSourceControlFileDialog::OnCancelClicked) ] ] ] ]
```

<a id="sym-1102772"></a>

## SSourceControlFileDialog::SetMessage

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 152 · function

```
void SSourceControlFileDialog::SetMessage(const FText & InMessage)
```

Выполняет присваивание Message из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в Message значение InMessage
```

<a id="sym-1102773"></a>

## SSourceControlFileDialog::SetWarning

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 157 · function

```
void SSourceControlFileDialog::SetWarning(const FText & InWarning)
```

Выполняет присваивание Warning из InWarning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в Warning значение InWarning
```

<a id="sym-1102774"></a>

## SSourceControlFileDialog::SetFiles

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 162 · function

```
void SSourceControlFileDialog::SetFiles(const TArray<FSourceControlStateRef> & InFiles)
```

AST · строки 162–175

```
164 Перебор — for (const TSharedRef<ISourceControlState>& FileState : InFiles)
166   Вызывает FileTreeNodes.Add(MakeShared<FFileTreeItem>(FileState, true))
169 Вызывает SortFiles()
171 Если (FileTreeView.IsValid())
173   Вызывает FileTreeView->RequestTreeRefresh()
```

<a id="sym-1102775"></a>

## SSourceControlFileDialog::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 177 · function

```
EColumnSortMode::Type SSourceControlFileDialog::GetColumnSortMode(FName ColumnId) const
```

AST · строки 177–185

```
179 Если (SortByColumn != ColumnId)
181   Возвращает EColumnSortMode::None
184 Возвращает SortMode
```

<a id="sym-1102776"></a>

## SSourceControlFileDialog::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 187 · function

```
void SSourceControlFileDialog::OnColumnSortModeChanged(EColumnSortPriority::Type SortPriority,const FName & ColumnId,EColumnSortMode::Type InSortMode)
```

AST · строки 187–194

```
189 Записывает в SortByColumn значение ColumnId
190 Записывает в SortMode значение InSortMode
192 Вызывает SortFiles()
193 Вызывает FileTreeView->RequestListRefresh()
```

<a id="sym-1102777"></a>

## SSourceControlFileDialog::GetIconColumnContentVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 196 · function

```
EVisibility SSourceControlFileDialog::GetIconColumnContentVisibility() const
```

AST · строки 196–200

```
199 Возвращает GetColumnSortMode(SourceControlFileViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102778"></a>

## SSourceControlFileDialog::SortFiles

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 202 · function

```
void SSourceControlFileDialog::SortFiles()
```

AST · строки 202–216

```
204 Объявляет — TFunction<bool(const IFileViewTreeItem&, const IFileViewTreeItem&)> SortPredicate = SourceControlFileViewColumn::GetSortPredicate( SortMode, SortByColumn, bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default);
206 Если (SortPredicate)
208   Вызывает Algo::SortBy( FileTreeNodes, [](const FChangelistTreeItemPtr& ListViewItem) -> const IFileViewTreeItem& { return static_cast<IFileViewTreeItem&>(*ListViewItem); }, SortPredicate)
```

<a id="sym-1102779"></a>

## SSourceControlFileDialog::SortFiles::__anon673679970102

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 211 · function

```
const IFileViewTreeItem & SSourceControlFileDialog::SortFiles::__anon673679970102(const FChangelistTreeItemPtr& ListViewItem)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — []
212 Возвращает static_cast<IFileViewTreeItem&>(*ListViewItem)
```

<a id="sym-1102780"></a>

## SSourceControlFileDialog::OnGenerateRow

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 218 · function

```
TSharedRef<ITableRow> SSourceControlFileDialog::OnGenerateRow(TSharedPtr<IChangelistTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 218–223

```
220 Возвращает SNew(SFileTableRow, OwnerTable) .TreeItemToVisualize(InItem) .PathFlags(bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default)
```

<a id="sym-1102781"></a>

## SSourceControlFileDialog::Reset

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 225 · function

```
void SSourceControlFileDialog::Reset()
```

Выполняет присваивание bIsProceedButtonPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в bIsProceedButtonPressed значение false
```

<a id="sym-1102782"></a>

## SSourceControlFileDialog::SetWindow

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 230 · function

```
void SSourceControlFileDialog::SetWindow(TSharedPtr<SWindow> InWindow)
```

AST · строки 230–233

```
232 Записывает в Window значение MoveTemp(InWindow)
```

<a id="sym-1102783"></a>

## SSourceControlFileDialog::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 235 · function

```
FReply SSourceControlFileDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 235–247

```
237 Если ((InKeyEvent.GetKey() == EKeys::Enter && ProceedButton.IsValid()))
239   Возвращает OnProceedClicked()
241 Иначе
241   Если ((InKeyEvent.GetKey() == EKeys::Escape && CancelButton.IsValid()))
243     Возвращает OnCancelClicked()
246 Возвращает FReply::Unhandled()
```

<a id="sym-1102784"></a>

## SSourceControlFileDialog::GetMessage

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 249 · function

```
FText SSourceControlFileDialog::GetMessage() const
```

AST · строки 249–252

```
251 Возвращает Message
```

<a id="sym-1102785"></a>

## SSourceControlFileDialog::GetWarning

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 254 · function

```
FText SSourceControlFileDialog::GetWarning() const
```

AST · строки 254–257

```
256 Возвращает Warning
```

<a id="sym-1102786"></a>

## SSourceControlFileDialog::GetWarningVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 259 · function

```
EVisibility SSourceControlFileDialog::GetWarningVisibility() const
```

AST · строки 259–262

```
261 Возвращает (Warning.IsEmpty()) ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-1102787"></a>

## SSourceControlFileDialog::OnProceedClicked

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 264 · function

```
FReply SSourceControlFileDialog::OnProceedClicked()
```

AST · строки 264–270

```
266 Записывает в bIsProceedButtonPressed значение true
267 Вызывает CloseDialog()
269 Возвращает FReply::Handled()
```

<a id="sym-1102788"></a>

## SSourceControlFileDialog::OnCancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 272 · function

```
FReply SSourceControlFileDialog::OnCancelClicked()
```

AST · строки 272–278

```
274 Записывает в bIsProceedButtonPressed значение false
275 Вызывает CloseDialog()
277 Возвращает FReply::Handled()
```

<a id="sym-1102789"></a>

## SSourceControlFileDialog::CloseDialog

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.cpp, строка 280 · function

```
void SSourceControlFileDialog::CloseDialog()
```

AST · строки 280–286

```
282 Если (Window.IsValid())
284   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-1102790"></a>

## SSourceControlFileDialog::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 17 · function

```
SSourceControlFileDialog::SLATE_BEGIN_ARGS(SSourceControlFileDialog)
```

AST · строки 17–21

```
18 Инициализирует — : _Message() , _Warning() , _Files()
21 Пустое тело функции.
```

<a id="sym-1102791"></a>

## SSourceControlFileDialog::SLATE_ARGUMENT

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 24 · prototype

```
SSourceControlFileDialog::SLATE_ARGUMENT(FText,Message)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The message of the widget
```

<a id="sym-1102792"></a>

## SSourceControlFileDialog::SetMessage

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 46 · prototype

```
void SSourceControlFileDialog::SetMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102772)

Комментарий исходника

```
Sets the message of the widget

@param	InMessage	The string that the message should be set to
```

<a id="sym-1102793"></a>

## SSourceControlFileDialog::SetWarning

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 53 · prototype

```
void SSourceControlFileDialog::SetWarning(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102773)

Комментарий исходника

```
Sets the warning message of the widget

@param	InMessage	The string that the warning message should be set to
```

<a id="sym-1102794"></a>

## SSourceControlFileDialog::SetFiles

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 60 · prototype

```
void SSourceControlFileDialog::SetFiles(const TArray<FSourceControlStateRef> & InFiles)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102774)

Комментарий исходника

```
Sets source control files to display

@param	InFiles		The Source Control Files to display
```

<a id="sym-1102795"></a>

## SSourceControlFileDialog::Reset

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 63 · prototype

```
void SSourceControlFileDialog::Reset()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102781)

Комментарий исходника

```
Reset the state of this dialogs buttons
```

<a id="sym-1102796"></a>

## SSourceControlFileDialog::IsProceedButtonPressed

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 66 · function

```
bool SSourceControlFileDialog::IsProceedButtonPressed() const
```

AST · строки 66–66

```
66 Возвращает bIsProceedButtonPressed
```

<a id="sym-1102797"></a>

## SSourceControlFileDialog::SetWindow

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 72 · prototype

```
void SSourceControlFileDialog::SetWindow(TSharedPtr<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102782)

Комментарий исходника

```
Sets the owner's window handle
@param	InWindow	The window owning the dialog
```

<a id="sym-1102798"></a>

## SSourceControlFileDialog::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 76 · prototype

```
FReply SSourceControlFileDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102783)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1102799"></a>

## SSourceControlFileDialog::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 79 · prototype

```
EColumnSortMode::Type SSourceControlFileDialog::GetColumnSortMode(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102775)

<a id="sym-1102800"></a>

## SSourceControlFileDialog::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 81 · prototype

```
void SSourceControlFileDialog::OnColumnSortModeChanged(EColumnSortPriority::Type SortPriority,const FName & ColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102776)

<a id="sym-1102801"></a>

## SSourceControlFileDialog::GetIconColumnContentVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 83 · prototype

```
EVisibility SSourceControlFileDialog::GetIconColumnContentVisibility() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102777)

<a id="sym-1102802"></a>

## SSourceControlFileDialog::SortFiles

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 85 · prototype

```
void SSourceControlFileDialog::SortFiles()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102778)

<a id="sym-1102803"></a>

## SSourceControlFileDialog::OnGenerateRow

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 88 · prototype

```
TSharedRef<ITableRow> SSourceControlFileDialog::OnGenerateRow(TSharedPtr<IChangelistTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102780)

Комментарий исходника

```
Treeview callback
```

<a id="sym-1102804"></a>

## SSourceControlFileDialog::OnGetFileChildren

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 91 · function

```
void SSourceControlFileDialog::OnGetFileChildren(FChangelistTreeItemPtr InParent,TArray<FChangelistTreeItemPtr> & OutChildren)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1102805"></a>

## SSourceControlFileDialog::GetMessage

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 94 · prototype

```
FText SSourceControlFileDialog::GetMessage() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102784)

Комментарий исходника

```
Used to supply message text to the widget
```

<a id="sym-1102806"></a>

## SSourceControlFileDialog::GetWarning

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 97 · prototype

```
FText SSourceControlFileDialog::GetWarning() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102785)

Комментарий исходника

```
Used to supply warning text to the widget
```

<a id="sym-1102807"></a>

## SSourceControlFileDialog::GetWarningVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 100 · prototype

```
EVisibility SSourceControlFileDialog::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102786)

Комментарий исходника

```
Used to determine visibility of the warning
```

<a id="sym-1102808"></a>

## SSourceControlFileDialog::OnProceedClicked

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 103 · prototype

```
FReply SSourceControlFileDialog::OnProceedClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102787)

Комментарий исходника

```
Called when the proceed button is clicked
```

<a id="sym-1102809"></a>

## SSourceControlFileDialog::OnCancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 106 · prototype

```
FReply SSourceControlFileDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102788)

Комментарий исходника

```
Called when the cancel button is clicked
```

<a id="sym-1102810"></a>

## SSourceControlFileDialog::CloseDialog

Source/Editor/SourceControlWindows/Private/SSourceControlFileDialog.h, строка 109 · prototype

```
void SSourceControlFileDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102789)

Комментарий исходника

```
Closes the dialog by requesting the owning window to be destroyed
```

<a id="sym-1102811"></a>

## FHistoryRevisionListViewItem::FHistoryRevisionListViewItem

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 95 · function

```
FHistoryRevisionListViewItem::FHistoryRevisionListViewItem(const TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe> & InRevision)
```

AST · строки 95–106

```
97 Записывает в Description значение InRevision->GetDescription()
98 Записывает в UserName значение InRevision->GetUserName()
99 Записывает в ClientSpec значение InRevision->GetClientSpec()
100 Записывает в Action значение InRevision->GetAction()
101 Записывает в BranchSource значение InRevision->GetBranchSource().IsValid() ? InRevision->GetBranchSource()->GetFilename() : TEXT("")
102 Записывает в Date значение InRevision->GetDate()
103 Записывает в Revision значение InRevision->GetRevision()
104 Записывает в ChangelistNumber значение InRevision->GetCheckInIdentifier()
105 Записывает в FileSize значение InRevision->GetFileSize()
```

<a id="sym-1102812"></a>

## FHistoryFileListViewItem::FHistoryFileListViewItem

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 127 · function

```
FHistoryFileListViewItem::FHistoryFileListViewItem(const FString & InFileName)
```

AST · строки 127–130

```
128 Инициализирует — : FileName(InFileName)
129 Пустое тело функции.
```

<a id="sym-1102813"></a>

## GetFileListItem

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 159 · function

```
TSharedPtr<FHistoryFileListViewItem> GetFileListItem(TSharedPtr<FHistoryTreeItem> HistoryTreeItemIn)
```

AST · строки 159–179

```
161 Объявляет — TSharedPtr<FHistoryFileListViewItem> FileListItem;
163 Если (HistoryTreeItemIn.IsValid())
165   Записывает в FileListItem значение HistoryTreeItemIn->FileListItem
168   Если (!FileListItem.IsValid())
171     Объявляет — TSharedPtr<FHistoryTreeItem> ParentFileItem = HistoryTreeItemIn->Parent.Pin();
172     Вызывает check(ParentFileItem.IsValid())
173     Вызывает check(ParentFileItem->FileListItem.IsValid())
174     Записывает в FileListItem значение ParentFileItem->FileListItem
178 Возвращает FileListItem
```

<a id="sym-1102814"></a>

## GetAssetRevisionObject

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 190 · function

```
UObject * GetAssetRevisionObject(TSharedPtr<FHistoryTreeItem> HistoryTreeItemIn)
```

AST · строки 190–241

```
192 Объявляет — UObject* AssetObject = NULL;
193 Если (HistoryTreeItemIn.IsValid())
195   Объявляет — UPackage* AssetPackage = NULL;
197   Объявляет — TSharedPtr<FHistoryFileListViewItem> FileListItem = GetFileListItem(HistoryTreeItemIn);
198   Вызывает check(FileListItem.IsValid())
200   Объявляет — TSharedPtr<FHistoryRevisionListViewItem> RevisionListItem = HistoryTreeItemIn->RevisionListItem;
202   Если (RevisionListItem.IsValid())
205     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
206     Объявляет — FSourceControlStatePtr FileSourceControlState = SourceControlProvider.GetState(FileListItem->FileName, EStateCacheUsage::Use);
208     Если (FileSourceControlState.IsValid())
211       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> FileRevision = FileSourceControlState->FindHistoryRevision(RevisionListItem->Revision);
213       Объявляет — FString TempPackageName;
214       Если (FileRevision.IsValid())
217         Записывает в AssetPackage значение DiffUtils::LoadPackageForDiff(FileRevision)
221   Иначе
223     Объявляет — FString AssetPackageName;
224     Если (FPackageName::TryConvertFilenameToLongPackageName(FileListItem->FileName, /*out*/ AssetPackageName))
226       Записывает в AssetPackage значение FindObject<UPackage>(NULL, *AssetPackageName)
231   Объявляет — FString AssetName = FPaths::GetBaseFilename(FileListItem->FileName);
232   Записывает в AssetObject значение FindObject<UObject>(AssetPackage, *AssetName)
233   Если (AssetPackage && !AssetObject)
235     Записывает в AssetObject значение AssetPackage->FindAssetInPackage()
240 Возвращает AssetObject
```

<a id="sym-1102815"></a>

## GetRevisionInfo

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 250 · function

```
void GetRevisionInfo(TSharedPtr<FHistoryTreeItem> HistoryTreeItemIn,FRevisionInfo & RevisionInfoOut)
```

AST · строки 250–264

```
252 Записывает в RevisionInfoOut.Revision значение TEXT("")
255 Если (HistoryTreeItemIn.IsValid() && HistoryTreeItemIn->RevisionListItem.IsValid())
257   Объявляет — TSharedPtr<FHistoryRevisionListViewItem> RevisionListItem = HistoryTreeItemIn->RevisionListItem;
260   Записывает в RevisionInfoOut.Revision значение RevisionListItem->Revision
261   Записывает в RevisionInfoOut.Changelist значение RevisionListItem->ChangelistNumber
262   Записывает в RevisionInfoOut.Date значение RevisionListItem->Date
```

<a id="sym-1102816"></a>

## CanDiffSelectedItems

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 273 · function

```
bool CanDiffSelectedItems(TArray<TSharedPtr<FHistoryTreeItem>> const & SelectedItems,FText & ErrorTextOut)
```

AST · строки 273–314

```
275 Объявляет — bool bCanDiffSelected = false;
277 Если (SelectedItems.Num() > 2)
279   Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "TooManyToDiff", "Cannot diff more than two revisions.")
281 Иначе
281   Если (SelectedItems.Num() < 2)
283     Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "NotEnoughToDiff", "Need to select two revisions in order to compare one against the other.")
285   Иначе
287     Объявляет — TSharedPtr<FHistoryTreeItem> FirstSelection = SelectedItems[0];
288     Объявляет — TSharedPtr<FHistoryTreeItem> SecondSelection = SelectedItems[1];
290     Если (!FirstSelection.IsValid() || !SecondSelection.IsValid())
292       Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "InvalidSelection", "Invalid revisions selected.")
294     Иначе
294       Если (FirstSelection == SecondSelection)
296         Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "CannotDiffWithSelf", "You cannot diff a revision against itself.")
298       Иначе
298         Если (!FirstSelection->Parent.IsValid() && FirstSelection->RevisionListItem.IsValid() && FirstSelection->Children[0] == SecondSelection)
300           Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "CannotDiffWithSelf", "You cannot diff a revision against itself.")
302         Иначе
302           Если (!SecondSelection->Parent.IsValid() && FirstSelection->RevisionListItem.IsValid() && SecondSelection->Children[0] == FirstSelection)
304             Записывает в ErrorTextOut значение NSLOCTEXT("SourceControlHistory", "CannotDiffWithSelf", "You cannot diff a revision against itself.")
306           Иначе
309             Записывает в bCanDiffSelected значение true
313 Возвращает bCanDiffSelected
```

<a id="sym-1102817"></a>

## DiffHistoryItems

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 323 · function

```
bool DiffHistoryItems(TSharedPtr<FHistoryTreeItem> const FirstSelection,TSharedPtr<FHistoryTreeItem> const SecondSelection)
```

AST · строки 323–385

```
325 Объявляет — bool bDiffPerformed = false;
327 Если (FirstSelection.IsValid() && SecondSelection.IsValid())
329   Объявляет — TSharedPtr<FHistoryFileListViewItem> FirstSelectionFileItem = GetFileListItem(FirstSelection);
330   Объявляет — TSharedPtr<FHistoryFileListViewItem> SecondSelectionFileItem = GetFileListItem(SecondSelection);
333   Объявляет — UObject* LeftDiffAsset = NULL;
334   Объявляет — FRevisionInfo LeftVersionInfo;
335   Объявляет — UObject* RightDiffAsset = NULL;
336   Объявляет — FRevisionInfo RightVersionInfo;
338   Объявляет — bool bIsForSingleAsset = (FirstSelectionFileItem == SecondSelectionFileItem);
340   Если (bIsForSingleAsset)
342     Объявляет — bool bFirstSelectionIsCurrentVersion = FirstSelection->FileListItem.IsValid();
343     Объявляет — bool bSecondSelectionIsCurrentVersion = SecondSelection->FileListItem.IsValid();
347     Объявляет — bool bSecondSelectionIsNewer = !bFirstSelectionIsCurrentVersion && (bSecondSelectionIsCurrentVersion ||(SecondSelection->RevisionListItem->Date > FirstSelection->RevisionListItem->Date));
350     Если (bSecondSelectionIsNewer)
352       Записывает в RightDiffAsset значение GetAssetRevisionObject(SecondSelection)
353       Вызывает GetRevisionInfo(SecondSelection, RightVersionInfo)
354       Записывает в LeftDiffAsset значение GetAssetRevisionObject(FirstSelection)
355       Вызывает GetRevisionInfo(FirstSelection, LeftVersionInfo)
357     Иначе
359       Записывает в LeftDiffAsset значение GetAssetRevisionObject(SecondSelection)
360       Вызывает GetRevisionInfo(SecondSelection, LeftVersionInfo)
361       Записывает в RightDiffAsset значение GetAssetRevisionObject(FirstSelection)
362       Вызывает GetRevisionInfo(FirstSelection, RightVersionInfo)
365   Иначе
368     Записывает в LeftDiffAsset значение GetAssetRevisionObject(FirstSelection)
369     Вызывает GetRevisionInfo(FirstSelection, LeftVersionInfo)
370     Записывает в RightDiffAsset значение GetAssetRevisionObject(SecondSelection)
371     Вызывает GetRevisionInfo(SecondSelection, RightVersionInfo)
375   Если ((LeftDiffAsset != NULL) && (RightDiffAsset != NULL))
377     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
378     Вызывает AssetToolsModule.Get().DiffAssets(LeftDiffAsset, RightDiffAsset, LeftVersionInfo, RightVersionInfo)
380     Записывает в bDiffPerformed значение true
384 Возвращает bDiffPerformed
```

<a id="sym-1102818"></a>

## FSourceControlHistoryRowDragDropOp::FSourceControlHistoryRowDragDropOp

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 396 · function

```
FSourceControlHistoryRowDragDropOp::FSourceControlHistoryRowDragDropOp()
```

AST · строки 396–399

```
397 Инициализирует — : PendingDropAction(EDropAction::None)
398 Пустое тело функции.
```

<a id="sym-1102819"></a>

## FSourceControlHistoryRowDragDropOp::New

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 407 · function

```
TSharedRef<FSourceControlHistoryRowDragDropOp> FSourceControlHistoryRowDragDropOp::New()
```

AST · строки 407–413

```
409 Объявляет — TSharedPtr<FSourceControlHistoryRowDragDropOp> NewOperation = MakeShareable(new FSourceControlHistoryRowDragDropOp);
410 Вызывает NewOperation->Construct()
412 Возвращает NewOperation.ToSharedRef()
```

<a id="sym-1102820"></a>

## FSourceControlHistoryRowDragDropOp::GetDefaultDecorator

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 439 · function

```
TSharedPtr<SWidget> FSourceControlHistoryRowDragDropOp::GetDefaultDecorator() const
```

AST · строки 439–460

```
441 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,3,0) [ SNew(SImage) .Image(this, &FSourceControlHistoryRowDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FSourceControlHistoryRowDragDropOp::GetHoverText) ] ]
```

<a id="sym-1102821"></a>

## FSourceControlHistoryRowDragDropOp::GetHoverText

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 468 · function

```
FText FSourceControlHistoryRowDragDropOp::GetHoverText() const
```

AST · строки 468–473

```
470 Возвращает !HoverText.IsEmpty() ? HoverText : NSLOCTEXT("SourceControlHistory", "DropActionToolTip_InvalidDropTarget", "Cannot drop here.")
```

<a id="sym-1102822"></a>

## FSourceControlHistoryRowDragDropOp::GetIcon

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 480 · function

```
FSlateBrush const * FSourceControlHistoryRowDragDropOp::GetIcon() const
```

AST · строки 480–485

```
482 Возвращает PendingDropAction != EDropAction::None ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
```

<a id="sym-1102823"></a>

## SHistoryRevisionListRowContent::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 495 · function

```
SHistoryRevisionListRowContent::SLATE_BEGIN_ARGS(SHistoryRevisionListRowContent)
```

AST · строки 495–497

```
496 Инициализирует — : _RevisionListItem()
497 Пустое тело функции.
```

<a id="sym-1102824"></a>

## SHistoryRevisionListRowContent::SLATE_EVENT

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 498 · function

```
SHistoryRevisionListRowContent::SLATE_EVENT(FOnDragDetected,OnDragDetected)
```

Границы Ctags · строки 498–530

```
517 Записывает в RevisionListItem значение InArgs._RevisionListItem
518 Вызывает check(RevisionListItem.IsValid())
520 Записывает в bHasChildren значение InArgs._HasChildren
522 Вызывает SMultiColumnTableRow< TSharedPtr<FHistoryTreeItem> >::Construct( FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .OnDragEnter(InArgs._OnDragEnter) .OnDragLeave(InArgs._OnDragLeave) .OnDrop(InArgs._OnDrop), InOwnerTableView )
```

<a id="sym-1102825"></a>

## SHistoryRevisionListRowContent::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 532 · function

```
TSharedRef<SWidget> SHistoryRevisionListRowContent::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 532–625

```
534 Вызывает check(RevisionListItem.IsValid())
536 Если ( ColumnName == TEXT("Revision") )
539   Объявляет — FString SCCAction = RevisionListItem->Action;
540   Объявляет — FName ResourceKey;
541   Если (SCCAction == FString(TEXT("add")))
543     Записывает в ResourceKey значение TEXT("SourceControl.Add")
545   Иначе
545     Если (SCCAction == FString(TEXT("edit")))
547       Записывает в ResourceKey значение TEXT("SourceControl.Edit")
549     Иначе
549       Если (SCCAction == FString(TEXT("delete")))
551         Записывает в ResourceKey значение TEXT("SourceControl.Delete")
553       Иначе
553         Если (SCCAction == FString(TEXT("branch")))
555           Записывает в ResourceKey значение TEXT("SourceControl.Branch")
557         Иначе
557           Если (SCCAction == FString(TEXT("integrate")))
559             Записывает в ResourceKey значение TEXT("SourceControl.Integrate")
561           Иначе
563             Записывает в ResourceKey значение TEXT("SourceControl.Edit")
567   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this) ) .Visibility(this, &SHistoryRevisionListRowContent::GetExpanderVisibility) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10,0,10,0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ResourceKey)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( FText::FromString(RevisionListItem->Revision) ) ]
593 Иначе
593   Если (ColumnName == TEXT("Changelist"))
595     Возвращает SNew(STextBlock) .Text( FText::AsNumber( RevisionListItem->ChangelistNumber, NULL, FInternationalization::Get().GetInvariantCulture() ) )
599   Иначе
599     Если (ColumnName == TEXT("Date"))
601       Возвращает SNew(STextBlock) .Text( RevisionListItem->Date > FDateTime::MinValue() == 0 ? FText() : FText::AsDateTime( RevisionListItem->Date ) )
605     Иначе
605       Если (ColumnName == TEXT("UserName"))
607         Возвращает SNew(STextBlock) .Text( FText::FromString( RevisionListItem->UserName ) )
611       Иначе
611         Если (ColumnName == TEXT("Description"))
613           Возвращает SNew(STextBlock) .Text(SSourceControlCommon::GetSingleLineChangelistDescription(FText::FromString(RevisionListItem->Description))) .ToolTipText(FText::FromString(RevisionListItem->Description)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis)
619         Иначе
621           Возвращает SNew(STextBlock) . Text( FText::Format( NSLOCTEXT("SourceControlHistory", "UnsupportedColumn", "Unsupported Column: {0}"), FText::FromName( ColumnName ) ) )
```

<a id="sym-1102826"></a>

## SHistoryRevisionListRowContent::GetExpanderVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 627 · function

```
EVisibility SHistoryRevisionListRowContent::GetExpanderVisibility() const
```

Выбирает возвращаемое выражение по условию bHasChildren. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 627–630

```
629 Возвращает bHasChildren ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102827"></a>

## SSourceControlHistoryWidget::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 643 · function

```
SSourceControlHistoryWidget::SLATE_BEGIN_ARGS(SSourceControlHistoryWidget)
```

AST · строки 643–646

```
644 Инициализирует — : _ParentWindow() , _SourceControlStates()
646 Пустое тело функции.
```

<a id="sym-1102828"></a>

## SSourceControlHistoryWidget::SLATE_ATTRIBUTE

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 648 · prototype

```
SSourceControlHistoryWidget::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1102829"></a>

## SSourceControlHistoryWidget::SSourceControlHistoryWidget

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 655 · function

```
SSourceControlHistoryWidget::SSourceControlHistoryWidget()
```

AST · строки 655–657

```
656 Пустое тело функции.
```

<a id="sym-1102830"></a>

## SSourceControlHistoryWidget::CreateDiffMenu

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 659 · prototype

```
void SSourceControlHistoryWidget::CreateDiffMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102860)

<a id="sym-1102831"></a>

## SSourceControlHistoryWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 661 · function

```
void SSourceControlHistoryWidget::Construct(const FArguments & InArgs)
```

AST · строки 661–737

```
663 Если (!UToolMenus::Get()->IsMenuRegistered(SourceControlHistoryContextMenu))
665   Объявляет — UToolMenu* ContextMenu = UToolMenus::Get()->RegisterMenu(SourceControlHistoryContextMenu);
666   Записывает в ContextMenu->bShouldCloseWindowAfterMenuSelection значение true
668   Вызывает ContextMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateStatic(&SSourceControlHistoryWidget::CreateDiffMenu))
671 Вызывает AddHistoryInfo(InArgs._SourceControlStates.Get())
672 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
674 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
676 Объявляет — const bool bUsesChangelists = ISourceControlModule::Get().GetProvider().UsesChangelists();
678 Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments().ColumnId("Revision") .DefaultLabel(NSLOCTEXT("SourceControl.HistoryPanel.Header", "Revision", "Revision")) .FillWidth(bUsesChangelists ? 100 : 200))
679 Если (bUsesChangelists)
681   Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments().ColumnId("Changelist") .DefaultLabel(NSLOCTEXT("SourceControl.HistoryPanel.Header", "Changelist", "ChangeList")) .FillWidth(100))
683 Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments().ColumnId("Date") .DefaultLabel(NSLOCTEXT("SourceControl.HistoryPanel.Header", "Date", "Date Submitted")) .FillWidth(250))
684 Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments().ColumnId("UserName") .DefaultLabel(NSLOCTEXT("SourceControl.HistoryPanel.Header", "UserName", "Submitted By")) .FillWidth(200))
685 Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments().ColumnId("Description") .DefaultLabel(NSLOCTEXT("SourceControl.HistoryPanel.Header", "Description", "Description")) .FillWidth(650))
687 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f,0.5f,0.5f,1.f)) [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.5f) [ SNew(SBorder) [ SNew(SBox) .WidthOverride(600) [ SAssignNew( MainHistoryListView, SHistoryFileListType) .TreeItemsSource( &HistoryCollection ) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SSourceControlHistoryWidget::OnRevisionPropertyChanged) .OnGenerateRow( this, &SSourceControlHistoryWidget::OnGenerateRowForHistoryFileList ) .OnGetChildren( this, &SSourceControlHistoryWidget::OnGetChildrenForHistoryFileList ) .OnContextMenuOpening(this, &SSourceControlHistoryWidget::OnCreateContextMenu ) .HeaderRow ( HeaderRow ) ] ] ] +SSplitter::Slot() .Value(0.5f) [ SAssignNew(AdditionalInfoItemsControl,SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ GetAdditionalInfoItemsControlContent() ] ] ] ]
731 Цикл — for (int32 i=0; i<HistoryCollection.Num(); i++)
733   Вызывает MainHistoryListView->SetItemExpansion(HistoryCollection[i],true)
736 Вызывает ParentWindow.Pin()->SetWidgetToFocusOnActivate(MainHistoryListView)
```

<a id="sym-1102832"></a>

## SSourceControlHistoryWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 742 · function

```
FReply SSourceControlHistoryWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 742–752

```
745 Если (InKeyEvent.GetKey() == EKeys::Escape)
747   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
748   Возвращает FReply::Handled()
751 Возвращает FReply::Unhandled()
```

<a id="sym-1102833"></a>

## SSourceControlHistoryWidget::GetAdditionalInfoItemsControlContent

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 758 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSourceControlHistoryWidget::GetAdditionalInfoItemsControlContent()
```

AST · строки 758–941

```
760 Объявляет — const float Padding = 2.f;
762 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.25f) [ //Text Column SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Revision", "Revision:")) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Date", "Date Submitted:")) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "SubmittedBy", "Submitted By:")) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Action", "Action:")) ] ] +SHorizontalBox::Slot() .FillWidth(0.25f) .Padding(20,0) [ //Data column SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetRevisionNumber) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetDate) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetUserName) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetAction) ] ] +SHorizontalBox::Slot() .FillWidth(0.25f) .Padding(50,0) [ //Text Column SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Changelist", "Changelist:")) .Visibility(ISourceControlModule::Get().GetProvider().UsesChangelists() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Workspace", "Workspace:")) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "FileSize", "File Size:")) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "BranchedFrom", "Branched From:")) ] ] +SHorizontalBox::Slot() .FillWidth(0.25f) .Padding(20,0) [ //Data column SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetChangelistNumber) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetClientSpec) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetFileSize) ] +SVerticalBox::Slot() .FillHeight(0.25f) .Padding(Padding) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SSourceControlHistoryWidget::GetBranchedFrom) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(Padding, 10, Padding, 5) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.HistoryPanel.Info", "Description", "Description:")) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .AutoWrapText(true) .Text(this, &SSourceControlHistoryWidget::GetDescription) ] ] ]
```

<a id="sym-1102834"></a>

## SSourceControlHistoryWidget::GetRevisionNumber

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 945 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SSourceControlHistoryWidget::GetRevisionNumber() const
```

AST · строки 945–952

```
947 Если (LastSelectedRevisionItem.IsValid())
949   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->Revision)
951 Возвращает FText::GetEmpty()
```

<a id="sym-1102835"></a>

## SSourceControlHistoryWidget::GetDate

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 955 · function

```
FText SSourceControlHistoryWidget::GetDate() const
```

AST · строки 955–962

```
957 Если (LastSelectedRevisionItem.IsValid() && LastSelectedRevisionItem.Pin()->Date != 0)
959   Возвращает FText::AsDateTime(LastSelectedRevisionItem.Pin()->Date)
961 Возвращает FText::GetEmpty()
```

<a id="sym-1102836"></a>

## SSourceControlHistoryWidget::GetUserName

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 965 · function

```
FText SSourceControlHistoryWidget::GetUserName() const
```

AST · строки 965–972

```
967 Если (LastSelectedRevisionItem.IsValid())
969   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->UserName)
971 Возвращает FText::GetEmpty()
```

<a id="sym-1102837"></a>

## SSourceControlHistoryWidget::GetAction

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 975 · function

```
FText SSourceControlHistoryWidget::GetAction() const
```

AST · строки 975–982

```
977 Если (LastSelectedRevisionItem.IsValid())
979   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->Action)
981 Возвращает FText::GetEmpty()
```

<a id="sym-1102838"></a>

## SSourceControlHistoryWidget::GetChangelistNumber

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 985 · function

```
FText SSourceControlHistoryWidget::GetChangelistNumber() const
```

AST · строки 985–994

```
987 Объявляет — static const bool bUsesChangelists = ISourceControlModule::Get().GetProvider().UsesChangelists();
988 Если (LastSelectedRevisionItem.IsValid() && bUsesChangelists)
991   Возвращает FText::AsNumber(LastSelectedRevisionItem.Pin()->ChangelistNumber, &FNumberFormattingOptions::DefaultNoGrouping())
993 Возвращает FText::GetEmpty()
```

<a id="sym-1102839"></a>

## SSourceControlHistoryWidget::GetClientSpec

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 997 · function

```
FText SSourceControlHistoryWidget::GetClientSpec() const
```

AST · строки 997–1004

```
999 Если (LastSelectedRevisionItem.IsValid())
1001   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->ClientSpec)
1003 Возвращает FText::GetEmpty()
```

<a id="sym-1102840"></a>

## SSourceControlHistoryWidget::GetFileSize

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1007 · function

```
FText SSourceControlHistoryWidget::GetFileSize() const
```

AST · строки 1007–1017

```
1009 Если (LastSelectedRevisionItem.IsValid())
1011   Объявляет — static const FNumberFormattingOptions FileSizeFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
1014   Возвращает FText::AsMemory(LastSelectedRevisionItem.Pin()->FileSize, &FileSizeFormatOptions)
1016 Возвращает FText::GetEmpty()
```

<a id="sym-1102841"></a>

## SSourceControlHistoryWidget::GetDescription

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1020 · function

```
FText SSourceControlHistoryWidget::GetDescription() const
```

AST · строки 1020–1027

```
1022 Если (LastSelectedRevisionItem.IsValid())
1024   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->Description)
1026 Возвращает FText::GetEmpty()
```

<a id="sym-1102842"></a>

## SSourceControlHistoryWidget::GetBranchedFrom

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1030 · function

```
FText SSourceControlHistoryWidget::GetBranchedFrom() const
```

AST · строки 1030–1037

```
1032 Если (LastSelectedRevisionItem.IsValid())
1034   Возвращает FText::FromString(LastSelectedRevisionItem.Pin()->BranchSource)
1036 Возвращает FText::GetEmpty()
```

<a id="sym-1102843"></a>

## SSourceControlHistoryWidget::OnGenerateRowForHistoryFileList

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1042 · function

```
TSharedRef<ITableRow> SSourceControlHistoryWidget::OnGenerateRowForHistoryFileList(TSharedPtr<FHistoryTreeItem> TreeItemPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1042–1090

```
1044 Объявляет — TSharedPtr<SWidget> RowContent;
1045 Если (TreeItemPtr->FileListItem.IsValid())
1047   Объявляет — TSharedPtr<FHistoryFileListViewItem> FileListItem = TreeItemPtr->FileListItem;
1048   Объявляет — FString FileName = FileListItem->FileName;
1049   Вызывает FPaths::MakePlatformFilename(FileName)
1051   Возвращает SNew(STableRow< TSharedPtr<FName> >, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( TEXT("BoldFont") )) .Text( FText::FromString(MoveTemp(FileName)) ) ] ] .OnDragDetected(this, &SSourceControlHistoryWidget::OnRowDragDetected) .OnDragEnter(this, &SSourceControlHistoryWidget::OnRowDragEnter, TreeItemPtr) .OnDragLeave(this, &SSourceControlHistoryWidget::OnRowDragLeave) .OnDrop(this, &SSourceControlHistoryWidget::OnRowDrop, TreeItemPtr)
1069 Иначе
1069   Если (TreeItemPtr->RevisionListItem.IsValid())
1071     Объявляет — TSharedPtr<FHistoryRevisionListViewItem> RevisionListItem = TreeItemPtr->RevisionListItem;
1073     Возвращает SNew(SHistoryRevisionListRowContent, OwnerTable) .RevisionListItem(RevisionListItem) .OnDragDetected(this, &SSourceControlHistoryWidget::OnRowDragDetected) .OnDragEnter(this, &SSourceControlHistoryWidget::OnRowDragEnter, TreeItemPtr) .OnDragLeave(this, &SSourceControlHistoryWidget::OnRowDragLeave) .OnDrop(this, &SSourceControlHistoryWidget::OnRowDrop, TreeItemPtr) .HasChildren(TreeItemPtr->Children.Num() > 0)
1084 Возвращает SNew(STableRow< TSharedPtr<FName> >, OwnerTable) [ SNew( STextBlock ) .Text( NSLOCTEXT("SourceControlHistory", "ErrorMessage", "---ERROR---") ) ]
```

<a id="sym-1102844"></a>

## SSourceControlHistoryWidget::AddHistoryInfo

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1095 · function

```
void SSourceControlHistoryWidget::AddHistoryInfo(const TArray<FSourceControlStateRef> & InStates)
```

AST · строки 1095–1134

```
1098 Цикл — for( TArray< FSourceControlStateRef >::TConstIterator Iter(InStates); Iter; Iter++)
1100   Объявляет — FSourceControlStateRef SourceControlState = *Iter;
1101   Объявляет — TSharedPtr<FHistoryTreeItem> FileItem = MakeShareable(new FHistoryTreeItem());
1102   Записывает в FileItem->FileListItem значение MakeShareable(new FHistoryFileListViewItem( SourceControlState->GetFilename() ))
1105   Цикл — for ( int32 HistoryIndex = 0; HistoryIndex < SourceControlState->GetHistorySize(); HistoryIndex++ )
1107     Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
1108     Вызывает check(Revision.IsValid())
1109     Объявляет — TSharedPtr<FHistoryTreeItem> RevisionItem = MakeShareable(new FHistoryTreeItem());
1110     Записывает в RevisionItem->RevisionListItem значение MakeShareable(new FHistoryRevisionListViewItem( Revision.ToSharedRef() ))
1111     Вызывает FileItem->Children.Add(RevisionItem)
1112     Записывает в RevisionItem->Parent значение FileItem
1115     Если (HistoryIndex == 0 && HistoryCollection.Num() > 0)
1117       Записывает в FileItem->RevisionListItem значение RevisionItem->RevisionListItem
1121     Если (Revision->GetBranchSource().IsValid())
1123       Объявляет — TSharedPtr<FHistoryTreeItem> BranchFileItem = MakeShareable(new FHistoryTreeItem());
1125       Объявляет — const FString BranchRevisionName = FString::Printf(TEXT("%s #%d"), *Revision->GetBranchSource()->GetFilename(), Revision->GetBranchSource()->GetRevisionNumber());
1126       Записывает в BranchFileItem->FileListItem значение MakeShareable(new FHistoryFileListViewItem( BranchRevisionName ))
1127       Вызывает RevisionItem->Children.Add(BranchFileItem)
1128       Записывает в BranchFileItem->Parent значение RevisionItem
1132   Вызывает HistoryCollection.Add(FileItem)
```

<a id="sym-1102845"></a>

## SSourceControlHistoryWidget::OnGetChildrenForHistoryFileList

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1139 · function

```
void SSourceControlHistoryWidget::OnGetChildrenForHistoryFileList(TSharedPtr<FHistoryTreeItem> InItem,TArray<TSharedPtr<FHistoryTreeItem>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1139–1142

```
1141 Записывает в OutChildren значение InItem->Children
```

<a id="sym-1102846"></a>

## SSourceControlHistoryWidget::OnRevisionPropertyChanged

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1150 · function

```
void SSourceControlHistoryWidget::OnRevisionPropertyChanged(TSharedPtr<FHistoryTreeItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1150–1167

```
1152 Вызывает LastSelectedRevisionItem.Reset()
1153 Если (Item.IsValid())
1155   Если (Item->RevisionListItem.IsValid())
1157     Записывает в LastSelectedRevisionItem значение Item->RevisionListItem
1159   Иначе
1159     Если (Item->Children.Num() > 0 && Item->Children[0]->RevisionListItem.IsValid())
1161       Записывает в LastSelectedRevisionItem значение Item->Children[0]->RevisionListItem
1166 Вызывает AdditionalInfoItemsControl->SetContent(GetAdditionalInfoItemsControlContent())
```

<a id="sym-1102847"></a>

## SSourceControlHistoryWidget::OnCreateContextMenu

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1170 · function

```
TSharedPtr<SWidget> SSourceControlHistoryWidget::OnCreateContextMenu()
```

AST · строки 1170–1200

```
1172 Объявляет — FToolMenuContext Context;
1173 Объявляет — USourceControlHistoryWidgetContext* SourceControlHistoryWidgetContext = NewObject<USourceControlHistoryWidgetContext>();
1174 Записывает в SourceControlHistoryWidgetContext->HistoryWidget значение SharedThis(this)
1176 Перебор — for (TSharedPtr<FHistoryTreeItem> Item : MainHistoryListView->GetSelectedItems())
1178   Если (Item->Parent.IsValid())
1180     Объявляет — TSharedPtr<FHistoryTreeItem> Parent = Item->Parent.Pin();
1182     Объявляет — USourceControlHistoryWidgetContext::SelectedItem ItemInfo;
1183     Если (Parent->FileListItem)
1185       Записывает в ItemInfo.FileName значение Parent->FileListItem->FileName
1186       Записывает в ItemInfo.Revision значение Item->RevisionListItem->Revision
1188       Вызывает SourceControlHistoryWidgetContext->GetSelectedItems().Add(ItemInfo)
1193 Вызывает Context.AddObject(SourceControlHistoryWidgetContext)
1194 Если (UToolMenu* GeneratedContextMenu = UToolMenus::Get()->GenerateMenu(SourceControlHistoryContextMenu, Context))
1196   Возвращает UToolMenus::Get()->GenerateWidget(GeneratedContextMenu)
1199 Возвращает SNullWidget::NullWidget
```

<a id="sym-1102848"></a>

## SSourceControlHistoryWidget::CanDiffAgainstPreviousRev

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1203 · function

```
bool SSourceControlHistoryWidget::CanDiffAgainstPreviousRev() const
```

AST с фрагментами · строки 1203–1251

```
1205 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1208 Если (SelectedRevs.Num() == 1 && SelectedRevs[0].IsValid())
1210   Объявляет — TSharedPtr<FHistoryTreeItem> SelectedItem = SelectedRevs[0];
1212   Если (SelectedItem->Parent.IsValid())
1215     Объявляет — TSharedPtr<FHistoryTreeItem> FileItem = SelectedItem->Parent.Pin();
1216     Вызывает check(FileItem.IsValid())
1220     Если (FileItem->FileListItem == nullptr)
1222       Записывает в SelectedItem значение FileItem
1223       Записывает в FileItem значение FileItem->Parent.Pin()
1224       Вызывает check(FileItem.IsValid())
1227     Объявляет — int32 RevIndex = FileItem->Children.Find(SelectedItem);
1228     Вызывает check(RevIndex != INDEX_NONE)
1229     Если (RevIndex == FileItem->Children.Num()-1)
1231       Объявляет — int32 FileIndex = HistoryCollection.Find(FileItem);
1232       Вызывает check(FileIndex != INDEX_NONE)
1233       Возвращает (FileIndex < HistoryCollection.Num()-1)
1236   Иначе
1240     Объявляет — const int32 FileIndex = HistoryCollection.Find(SelectedItem);
1241     Если (FileIndex > 0 && FileIndex == HistoryCollection.Num() - 1)
1243       Возвращает (SelectedItem->Children.Num() > 1)
1247   Возвращает true
1250 Возвращает false
```

<a id="sym-1102849"></a>

## SSourceControlHistoryWidget::OnDiffAgainstPreviousRev

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1254 · function

```
void SSourceControlHistoryWidget::OnDiffAgainstPreviousRev()
```

AST · строки 1254–1354

```
1256 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1258 Если (SelectedRevs.Num() > 0 && SelectedRevs[0].IsValid())
1260   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1262   Объявляет — TSharedPtr<FHistoryTreeItem> SelectedItem = SelectedRevs[0];
1265   Если (!SelectedItem->RevisionListItem.IsValid())
1267     Объявляет — TSharedPtr<FHistoryTreeItem> ParentItem = SelectedItem->Parent.Pin();
1268     Если (ParentItem.IsValid() && ParentItem->RevisionListItem.IsValid())
1270       Записывает в SelectedItem значение ParentItem
1274   Объявляет — UObject* SelectedAsset = GetAssetRevisionObject(SelectedItem);
1276   Если (SelectedItem->RevisionListItem.IsValid())
1278     Объявляет — TSharedPtr<FHistoryTreeItem> FileItem;
1279     Объявляет — int32 RevIndex;
1281     Если (SelectedItem->Parent.IsValid())
1283       Записывает в FileItem значение SelectedItem->Parent.Pin()
1284       Вызывает check(FileItem.IsValid())
1288       Записывает в RevIndex значение FileItem->Children.Find(SelectedItem)
1289       Вызывает check(RevIndex != INDEX_NONE)
1291     Иначе
1295       Записывает в FileItem значение SelectedItem
1296       Записывает в RevIndex значение 0
1300     Объявляет — TSharedPtr<FHistoryTreeItem> PreRevisionItem;
1302     Если (RevIndex == FileItem->Children.Num()-1)
1305       Объявляет — int32 FileIndex = HistoryCollection.Find(FileItem);
1306       Вызывает check(FileIndex != INDEX_NONE)
1308       Если (FileIndex < HistoryCollection.Num()-1)
1311         Объявляет — TSharedPtr<FHistoryTreeItem> PrevFileItem = HistoryCollection[FileIndex+1];
1312         Вызывает check(PrevFileItem.IsValid())
1313         Если (PrevFileItem->Children.Num() > 0)
1315           Записывает в PreRevisionItem значение PrevFileItem->Children[0]
1319     Иначе
1322       Записывает в PreRevisionItem значение FileItem->Children[RevIndex+1]
1325     Объявляет — UObject* PreviousAsset = GetAssetRevisionObject(PreRevisionItem);
1327     Если ((SelectedAsset != NULL) && (PreviousAsset != NULL))
1329       Объявляет — FRevisionInfo OldRevisionInfo;
1330       Вызывает GetRevisionInfo(PreRevisionItem, OldRevisionInfo)
1331       Объявляет — FRevisionInfo NewRevisionInfo;
1332       Вызывает GetRevisionInfo(SelectedItem, NewRevisionInfo)
1334       Вызывает AssetToolsModule.Get().DiffAssets(PreviousAsset, SelectedAsset, OldRevisionInfo, NewRevisionInfo)
1336     Иначе
1338       Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("SourceControl.HistoryWindow", "UnableToLoadAssets", "Unable to load assets to diff. Content may no longer be supported?"))
1341   Иначе
1341     Если (SelectedAsset != NULL)
1344       Вызывает check(SelectedItem->FileListItem.IsValid())
1346       Объявляет — FString const AssetName = SelectedAsset->GetName();
1347       Объявляет — FString PackageName;
1348       Если (FPackageName::TryConvertFilenameToLongPackageName(SelectedItem->FileListItem->FileName, /*out*/ PackageName))
1350         Вызывает AssetToolsModule.Get().DiffAgainstDepot(SelectedAsset, PackageName, AssetName)
```

<a id="sym-1102850"></a>

## SSourceControlHistoryWidget::CanDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1357 · function

```
bool SSourceControlHistoryWidget::CanDiffAgainstWorkspace() const
```

AST · строки 1357–1362

```
1360 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1361 Возвращает (SelectedRevs.Num() == 1 && SelectedRevs[0].IsValid() && HistoryCollection[0] != SelectedRevs[0])
```

<a id="sym-1102851"></a>

## SSourceControlHistoryWidget::OnDiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1365 · function

```
void SSourceControlHistoryWidget::OnDiffAgainstWorkspace()
```

AST · строки 1365–1418

```
1367 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1369 Если (SelectedRevs.Num() > 0 && SelectedRevs[0].IsValid())
1371   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1373   Объявляет — TSharedPtr<FHistoryTreeItem> SelectedItem = SelectedRevs[0];
1376   Если (!SelectedItem->RevisionListItem.IsValid())
1378     Объявляет — TSharedPtr<FHistoryTreeItem> ParentItem = SelectedItem->Parent.Pin();
1379     Если (ParentItem.IsValid() && ParentItem->RevisionListItem.IsValid())
1381       Записывает в SelectedItem значение ParentItem
1385   Объявляет — UObject* SelectedAsset = GetAssetRevisionObject(SelectedItem);
1387   Если (SelectedItem->RevisionListItem.IsValid())
1389     Объявляет — UObject* CurrentAsset = (HistoryCollection.Num() > 0 ? GetAssetRevisionObject(HistoryCollection[0]) : nullptr);
1391     Если ((SelectedAsset != NULL) && (CurrentAsset != NULL))
1393       Объявляет — FRevisionInfo OldRevisionInfo;
1394       Вызывает GetRevisionInfo(SelectedItem, OldRevisionInfo)
1395       Объявляет — FRevisionInfo NewRevisionInfo;
1396       Записывает в NewRevisionInfo.Revision значение TEXT("")
1398       Вызывает AssetToolsModule.Get().DiffAssets(SelectedAsset, CurrentAsset, OldRevisionInfo, NewRevisionInfo)
1400     Иначе
1402       Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("SourceControl.HistoryWindow", "UnableToLoadAssets", "Unable to load assets to diff. Content may no longer be supported?"))
1405   Иначе
1405     Если (SelectedAsset != NULL)
1408       Вызывает check(SelectedItem->FileListItem.IsValid())
1410       Объявляет — FString const AssetName = SelectedAsset->GetName();
1411       Объявляет — FString PackageName;
1412       Если (FPackageName::TryConvertFilenameToLongPackageName(SelectedItem->FileListItem->FileName, /*out*/ PackageName))
1414         Вызывает AssetToolsModule.Get().DiffAgainstDepot(SelectedAsset, PackageName, AssetName)
```

<a id="sym-1102852"></a>

## SSourceControlHistoryWidget::CanDiff

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1425 · function

```
bool SSourceControlHistoryWidget::CanDiff()
```

AST · строки 1425–1428

```
1427 Возвращает ISourceControlModule::Get().GetProvider().AllowsDiffAgainstDepot()
```

<a id="sym-1102853"></a>

## SSourceControlHistoryWidget::CanDiffSelected

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1435 · function

```
bool SSourceControlHistoryWidget::CanDiffSelected() const
```

AST · строки 1435–1442

```
1438 Объявляет — FText ThrowAwayErrorText;
1440 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1441 Возвращает CanDiffSelectedItems(SelectedRevs, ThrowAwayErrorText)
```

<a id="sym-1102854"></a>

## SSourceControlHistoryWidget::OnDiffSelected

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1448 · function

```
void SSourceControlHistoryWidget::OnDiffSelected() const
```

AST · строки 1448–1458

```
1450 Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > SelectedRevs = MainHistoryListView->GetSelectedItems();
1451 Если (SelectedRevs.Num() >= 2)
1453   Если (!DiffHistoryItems(SelectedRevs[0], SelectedRevs[1]))
1455     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("SourceControl.HistoryWindow", "UnableToLoadAssets", "Unable to load assets to diff. Content may no longer be supported?"))
```

<a id="sym-1102855"></a>

## SSourceControlHistoryWidget::CreateDiffSelectedMenu

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1463 · function

```
void SSourceControlHistoryWidget::CreateDiffSelectedMenu(FToolMenuSection & InSection)
```

AST · строки 1463–1477

```
1465 Если (CanDiffSelected())
1467   Вызывает InSection.AddMenuEntry( TEXT("DiffSelected"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffSelected", "Diff Selected"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffSelectedTooltip", "Diff the two assets that you have selected."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlHistoryWidget::OnDiffSelected) ) )
```

<a id="sym-1102856"></a>

## SSourceControlHistoryWidget::OnRowDragDetected

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1488 · function

```
FReply SSourceControlHistoryWidget::OnRowDragDetected(FGeometry const & MyGeometry,FPointerEvent const & MouseEvent) const
```

AST · строки 1488–1504

```
1490 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1492   Объявляет — TSharedRef<FSourceControlHistoryRowDragDropOp> DragOperation = FSourceControlHistoryRowDragDropOp::New();
1495   Записывает в DragOperation->SelectedItems значение MainHistoryListView->GetSelectedItems()
1496   Вызывает check(DragOperation->SelectedItems.Num() > 0)
1498   Возвращает FReply::Handled().BeginDragDrop(DragOperation)
1500 Иначе
1502   Возвращает FReply::Unhandled()
```

<a id="sym-1102857"></a>

## SSourceControlHistoryWidget::OnRowDragEnter

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1515 · function

```
void SSourceControlHistoryWidget::OnRowDragEnter(FDragDropEvent const & DragDropEvent,TSharedPtr<FHistoryTreeItem> const HoveredItem) const
```

AST · строки 1515–1569

```
1517 Объявляет — TSharedPtr<FSourceControlHistoryRowDragDropOp> DragRowOp = DragDropEvent.GetOperationAs<FSourceControlHistoryRowDragDropOp>();
1518 Если (DragRowOp.IsValid())
1520   Записывает в DragRowOp->PendingDropAction значение FSourceControlHistoryRowDragDropOp::EDropAction::None
1522   Объявляет — TArray< TSharedPtr<FHistoryTreeItem> > DiffingItems = DragRowOp->SelectedItems;
1523   Вызывает check(HoveredItem.IsValid())
1524   Вызывает DiffingItems.Add(HoveredItem)
1526   Если (CanDiffSelectedItems(DiffingItems, DragRowOp->HoverText))
1528     Записывает в DragRowOp->PendingDropAction значение FSourceControlHistoryRowDragDropOp::EDropAction::Diff
1530     Объявляет — FText const RevisionFormatText = NSLOCTEXT("SourceControlHistory", "Revision", "Revision {0}");
1531     Объявляет — FText const CurrentRevisionText = NSLOCTEXT("SourceControlHistory", "CurrentRevsion", "Current Revision");
1533     Вызывает check(DragRowOp->SelectedItems.Num() > 0)
1534     Объявляет — TSharedPtr<FHistoryTreeItem> DraggedItem = DiffingItems[0];
1536     Объявляет — FText DraggedRevisionText = CurrentRevisionText;
1537     Если (DraggedItem->RevisionListItem.IsValid())
1539       Записывает в DraggedRevisionText значение FText::Format(RevisionFormatText, FText::FromString(DraggedItem->RevisionListItem->Revision))
1543     Объявляет — FText HoveredRevisionText = CurrentRevisionText;
1544     Если (HoveredItem->RevisionListItem.IsValid())
1546       Записывает в HoveredRevisionText значение FText::Format(RevisionFormatText, FText::FromString(HoveredItem->RevisionListItem->Revision))
1549     Объявляет — TSharedPtr<FHistoryFileListViewItem> const DraggedFileItem = GetFileListItem(DraggedItem);
1552     Объявляет — FString const DraggedFileName = FPaths::GetBaseFilename(DraggedFileItem->FileName);
1553     Объявляет — FText const NamedRevisionTextFormat = NSLOCTEXT("SourceControlHistory", "NamedRevision", "{0} ({1})");
1554     Записывает в DraggedRevisionText значение FText::Format(NamedRevisionTextFormat, FText::FromString(DraggedFileName), DraggedRevisionText)
1556     Объявляет — TSharedPtr<FHistoryFileListViewItem> const HoveredFileItem = GetFileListItem(HoveredItem);
1558     Если (DraggedFileItem != HoveredFileItem)
1561       Объявляет — FString const HoveredFileName = FPaths::GetBaseFilename(HoveredFileItem->FileName);
1562       Записывает в HoveredRevisionText значение FText::Format(NamedRevisionTextFormat, FText::FromString(HoveredFileName), HoveredRevisionText)
1565     Объявляет — FText const DropToDiffTextFormat = NSLOCTEXT("SourceControlHistory", "DropToDiff", "Drop {0} to diff against: {1}.");
1566     Записывает в DragRowOp->HoverText значение FText::Format(DropToDiffTextFormat, DraggedRevisionText, HoveredRevisionText)
```

<a id="sym-1102858"></a>

## SSourceControlHistoryWidget::OnRowDragLeave

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1578 · function

```
void SSourceControlHistoryWidget::OnRowDragLeave(FDragDropEvent const & DragDropEvent) const
```

AST · строки 1578–1586

```
1580 Объявляет — TSharedPtr<FSourceControlHistoryRowDragDropOp> DragRowOp = DragDropEvent.GetOperationAs<FSourceControlHistoryRowDragDropOp>();
1581 Если (DragRowOp.IsValid())
1583   Записывает в DragRowOp->HoverText значение FText::GetEmpty()
1584   Записывает в DragRowOp->PendingDropAction значение FSourceControlHistoryRowDragDropOp::EDropAction::None
```

<a id="sym-1102859"></a>

## SSourceControlHistoryWidget::OnRowDrop

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1597 · function

```
FReply SSourceControlHistoryWidget::OnRowDrop(FDragDropEvent const & DragDropEvent,TSharedPtr<FHistoryTreeItem> const HoveredItem) const
```

AST · строки 1597–1611

```
1599 Объявляет — TSharedPtr<FSourceControlHistoryRowDragDropOp> DragRowOp = DragDropEvent.GetOperationAs<FSourceControlHistoryRowDragDropOp>();
1600 Если (DragRowOp.IsValid())
1602   Если (DragRowOp->PendingDropAction == FSourceControlHistoryRowDragDropOp::EDropAction::Diff)
1604     Вызывает check(DragRowOp->SelectedItems.Num() > 0)
1605     Вызывает DiffHistoryItems(DragRowOp->SelectedItems[0], HoveredItem)
1607     Возвращает FReply::Handled()
1610 Возвращает FReply::Unhandled()
```

<a id="sym-1102860"></a>

## SSourceControlHistoryWidget::CreateDiffMenu

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1632 · function

```
void SSourceControlHistoryWidget::CreateDiffMenu(UToolMenu * InToolMenu)
```

AST · строки 1632–1675

```
1634 Объявляет — USourceControlHistoryWidgetContext* FoundContext = InToolMenu->FindContext<USourceControlHistoryWidgetContext>();
1635 Если (!FoundContext)
1637   Завершает вызов без значения
1640 Объявляет — TSharedPtr<SSourceControlHistoryWidget> PinnedHistoryWidget = FoundContext->HistoryWidget.Pin();
1641 Если (!PinnedHistoryWidget)
1643   Завершает вызов без значения
1646 Если (!CanDiff())
1648   Завершает вызов без значения
1651 Объявляет — FToolMenuSection& DiffSection = InToolMenu->AddSection("DiffTools");
1652 Вызывает DiffSection.AddMenuEntry( TEXT("DiffAgainstPrevious"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstPrev", "Diff Against Previous Revision"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstPrevTooltip", "See changes between this revision and the previous one."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(PinnedHistoryWidget.Get(), &SSourceControlHistoryWidget::OnDiffAgainstPreviousRev), FCanExecuteAction::CreateSP(PinnedHistoryWidget.Get(), &SSourceControlHistoryWidget::CanDiffAgainstPreviousRev) ) )
1663 Вызывает DiffSection.AddMenuEntry( TEXT("DiffAgainstWorkspace"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstWorkspace", "Diff Against Workspace File"), NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstWorkspaceTooltip", "See changes between this revision and your version of the asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(PinnedHistoryWidget.Get(), &SSourceControlHistoryWidget::OnDiffAgainstWorkspace), FCanExecuteAction::CreateSP(PinnedHistoryWidget.Get(), &SSourceControlHistoryWidget::CanDiffAgainstWorkspace) ) )
1674 Вызывает DiffSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateSP(PinnedHistoryWidget.Get(), &SSourceControlHistoryWidget::CreateDiffSelectedMenu))
```

<a id="sym-1102861"></a>

## FSourceControlWindows::DisplayRevisionHistory

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1677 · function

```
void FSourceControlWindows::DisplayRevisionHistory(const TArray<FString> & InPackageNames)
```

AST · строки 1677–1745

```
1680 Вызывает FModuleManager::Get().LoadModule(TEXT("SourceControlWindows"))
1682 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1685 Объявляет — TArray<FString> PackageFilenames = SourceControlHelpers::PackageFilenames(InPackageNames);
1686 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
1687 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
1688 Если (SourceControlProvider.Execute(UpdateStatusOperation, PackageFilenames))
1690   Объявляет — TArray< FSourceControlStateRef > SourceControlStates;
1691   Перебор — for(const FString& PackageFilename : PackageFilenames)
1693     Объявляет — TArray<FString> RevisionName;
1694     Вызывает RevisionName.Add(PackageFilename)
1696     Цикл с условием — while(RevisionName.Num() != 0)
1698       Объявляет — int32 InitialNum = SourceControlStates.Num();
1699       Вызывает SourceControlProvider.GetState(RevisionName, SourceControlStates, EStateCacheUsage::Use)
1700       Объявляет — int32 NewNum = SourceControlStates.Num();
1701       Вызывает ensure(NewNum >= InitialNum)
1703       Вызывает RevisionName.Empty()
1705       Если (NewNum > InitialNum)
1707         Объявляет — int32 HistorySize = SourceControlStates.Last()->GetHistorySize();
1708         Если ( HistorySize > 0 )
1710           Объявляет — TSharedPtr<class ISourceControlRevision, ESPMode::ThreadSafe> InitialHistory = SourceControlStates.Last()->GetHistoryItem(HistorySize - 1);
1711           Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> BranchSource = InitialHistory->GetBranchSource();
1712           Если ( BranchSource.IsValid() )
1714             Вызывает RevisionName.Add(BranchSource->GetFilename())
1721   Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title( NSLOCTEXT("SourceControl.HistoryWindow", "Title", "File History") ) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(FVector2D(1000, 400));
1727   Объявляет — TSharedRef<SSourceControlHistoryWidget> SourceControlWidget = SNew(SSourceControlHistoryWidget) .ParentWindow(NewWindow) .SourceControlStates(SourceControlStates);
1733   Вызывает NewWindow->SetContent( SourceControlWidget )
1735   Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
1736   Если (RootWindow.IsValid())
1738     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())
1740   Иначе
1742     Вызывает FSlateApplication::Get().AddWindow(NewWindow)
```

<a id="sym-1102862"></a>

## FSourceControlWindows::DiffAgainstWorkspace

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1747 · function

```
bool FSourceControlWindows::DiffAgainstWorkspace(const FString & InFileName)
```

AST · строки 1747–1774

```
1749 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1751 Объявляет — UObject* SelectedAsset = nullptr;
1752 Объявляет — FString AssetPackageName;
1754 Если (FPackageName::TryConvertFilenameToLongPackageName(InFileName, AssetPackageName))
1756   Объявляет — UPackage* AssetPackage = LoadPackage(nullptr, *AssetPackageName, LOAD_None);
1759   Объявляет — FString AssetName = FPaths::GetBaseFilename(InFileName);
1760   Записывает в SelectedAsset значение FindObject<UObject>(AssetPackage, *AssetName)
1762   Если (!SelectedAsset && AssetPackage)
1764     Записывает в SelectedAsset значение AssetPackage->FindAssetInPackage()
1768 Если (SelectedAsset)
1770   Вызывает AssetToolsModule.Get().DiffAgainstDepot(SelectedAsset, AssetPackageName, SelectedAsset->GetName())
1773 Возвращает !!SelectedAsset
```

<a id="sym-1102863"></a>

## FSourceControlWindows::DiffAgainstShelvedFile

Source/Editor/SourceControlWindows/Private/SSourceControlHistory.cpp, строка 1776 · function

```
bool FSourceControlWindows::DiffAgainstShelvedFile(const FSourceControlStateRef & InFileState)
```

AST · строки 1776–1840

```
1778 Если (InFileState->GetHistorySize() == 0)
1780   Возвращает false
1783 Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = InFileState->GetHistoryItem(0);
1784 Вызывает check(Revision.IsValid())
1786 Объявляет — UObject* SelectedAsset = nullptr;
1788 Объявляет — FString AssetPackageName;
1789 Если (FPackageName::TryConvertFilenameToLongPackageName(InFileState->GetFilename(), AssetPackageName))
1791   Объявляет — UPackage* AssetPackage = LoadPackage(nullptr, *AssetPackageName, LOAD_None);
1794   Объявляет — FString AssetName = FPaths::GetBaseFilename(InFileState->GetFilename());
1795   Записывает в SelectedAsset значение FindObject<UObject>(AssetPackage, *AssetName)
1797   Если (!SelectedAsset && AssetPackage)
1799     Записывает в SelectedAsset значение AssetPackage->FindAssetInPackage()
1803 Если (SelectedAsset)
1805   Объявляет — FString TempFileName;
1806   Если (Revision->Get(TempFileName))
1809     Объявляет — const FPackagePath TempPackagePath = FPackagePath::FromLocalPath(TempFileName);
1810     Объявляет — const FPackagePath OriginalPackagePath = FPackagePath::FromLocalPath(InFileState->GetFilename());
1811     Если (UPackage* TempPackage = DiffUtils::LoadPackageForDiff(TempPackagePath, OriginalPackagePath))
1814       Объявляет — UObject* ShelvedObject = FindObject<UObject>(TempPackage, *SelectedAsset->GetName());
1816       Если (ShelvedObject == nullptr)
1818         Записывает в ShelvedObject значение TempPackage->FindAssetInPackage()
1821       Если (ShelvedObject != nullptr)
1824         Объявляет — FRevisionInfo ShelvedRevision;
1825         Записывает в ShelvedRevision.Changelist значение Revision->GetCheckInIdentifier()
1826         Записывает в ShelvedRevision.Revision значение TEXT("Shelved")
1827         Записывает в ShelvedRevision.Date значение Revision->GetDate()
1829         Объявляет — FRevisionInfo NewRevision;
1830         Записывает в NewRevision.Revision значение TEXT("")
1832         Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1833         Вызывает AssetToolsModule.Get().DiffAssets(ShelvedObject, SelectedAsset, ShelvedRevision, NewRevision)
1839 Возвращает !!SelectedAsset
```

<a id="sym-1102864"></a>

## FRevertTableRowState::FRevertTableRowState

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 55 · function

```
FRevertTableRowState::FRevertTableRowState(const FString & InPackageName,bool bInIsModified)
```

AST · строки 55–59

```
56 Инициализирует — : bIsModified(bInIsModified) , PackageName(InPackageName)
58 Пустое тело функции.
```

<a id="sym-1102865"></a>

## SSourceControlRevertRow::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 70 · function

```
SSourceControlRevertRow::SLATE_BEGIN_ARGS(SSourceControlRevertRow)
```

AST · строки 70–73

```
71 Инициализирует — : _ShowingContentVersePath(false)
72 Пустое тело функции.
```

<a id="sym-1102866"></a>

## SSourceControlRevertRow::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 81 · function

```
void SSourceControlRevertRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST с фрагментами · строки 81–90

```
83 Записывает в bIsModified значение InArgs._IsModified
85 Фрагмент с неоднозначным синтаксисом — CommonTableRowType::Construct( typename CommonTableRowType::FArguments() .TreeItemToVisualize(InArgs._TreeItemToVisualize) .PathFlags(InArgs._ShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default), InOwner)
89 Операция — ;
```

<a id="sym-1102867"></a>

## SSourceControlRevertRow::GenerateWidgetForColumn

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 92 · function

```
TSharedRef<SWidget> SSourceControlRevertRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 92–115

```
94 Если (ColumnName == SourceControlFileViewColumn::Name::Id() && bIsModified)
97   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ CommonTableRowType::GenerateWidgetForColumn(ColumnName) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("ContentBrowser.ContentDirty"))) .ToolTipText(LOCTEXT("ModifiedFileToolTip", "This file has been modified from the source version")) ]
114 Возвращает CommonTableRowType::GenerateWidgetForColumn(ColumnName)
```

<a id="sym-1102868"></a>

## IsRevertUnsavedEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 122 · function

```
bool IsRevertUnsavedEnabled()
```

AST · строки 122–132

```
124 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.RevertUnsaved.Enable")))
126   Возвращает CVar->GetBool()
128 Иначе
130   Возвращает false
```

<a id="sym-1102869"></a>

## SSourceControlRevertWidget::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 144 · function

```
SSourceControlRevertWidget::SLATE_BEGIN_ARGS(SSourceControlRevertWidget)
```

AST · строки 144–147

```
145 Инициализирует — : _ParentWindow() , _PackagesToRevert()
147 Пустое тело функции.
```

<a id="sym-1102870"></a>

## SSourceControlRevertWidget::SLATE_ATTRIBUTE

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 149 · function

```
SSourceControlRevertWidget::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 149–159

```
158 Пустое тело функции.
```

<a id="sym-1102871"></a>

## SSourceControlRevertWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 162 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSourceControlRevertWidget::Construct(const FArguments & InArgs)
```

AST · строки 162–314

```
164 Записывает в ParentFrame значение InArgs._ParentWindow.Get()
166 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
168 Вызывает InitializeListViewItemSource(InArgs._PackagesToRevert.Get())
169 Вызывает SortListViewItemSource()
171 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow);
173 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.Revert", "SelectFiles", "Select the files that should be reverted below")) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(RevertListView, SListViewType) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(SourceControlFileViewColumn::CheckBox::Id()) .FixedWidth(38.0f) [ SNew(SBox) .Padding(FMargin(6.0f, 3.0f, 6.0f, 3.0f)) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SSourceControlRevertWidget::OnGetColumnHeaderState) .IsEnabled(this, &SSourceControlRevertWidget::OnGetItemsEnabled) .OnCheckStateChanged(this, &SSourceControlRevertWidget::ColumnHeaderClicked) ] ] + SHeaderRow::Column(SourceControlFileViewColumn::Icon::Id()) .DefaultTooltip(SourceControlFileViewColumn::Icon::GetToolTipText()) .FillSized(18.0f) .HeaderContentPadding(FMargin(0.0f)) .SortMode(this, &SSourceControlRevertWidget::GetColumnSortMode, SourceControlFileViewColumn::Icon::Id()) .OnSort(this, &SSourceControlRevertWidget::OnColumnSortModeChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1.0f, 0.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSourceControlRevertWidget::GetIconColumnContentVisibility) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon")) ] ] ] +SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(LOCTEXT("Asset", "Asset")) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .FillWidth(5.0f) .SortMode(this, &SSourceControlRevertWidget::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlRevertWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(LOCTEXT("File", "File")) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .FillWidth(7.0f) .SortMode(this, &SSourceControlRevertWidget::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlRevertWidget::OnColumnSortModeChanged) +SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .FillWidth(2.0f) .SortMode(this, &SSourceControlRevertWidget::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlRevertWidget::OnColumnSortModeChanged) ) .ListItemsSource(&ListViewItemSource) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SSourceControlRevertWidget::OnGenerateRowForList) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f) .HAlign(HAlign_Left) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SSourceControlRevertWidget::RevertUnchangedToggled) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.Revert", "RevertUnchanged", "Revert Unchanged Only")) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get(), "PrimaryButton") .TextStyle(&FAppStyle::Get(), "PrimaryButtonText") .HAlign(HAlign_Center) .OnClicked(this, &SSourceControlRevertWidget::OKClicked) .IsEnabled(this, &SSourceControlRevertWidget::IsOKEnabled) .Text(this, &SSourceControlRevertWidget::GetOkText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SSourceControlRevertWidget::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ] ]
```

<a id="sym-1102872"></a>

## SSourceControlRevertWidget::GetPackagesToRevert

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 322 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSourceControlRevertWidget::GetPackagesToRevert(TArray<FString> & OutPackagesToRevert)
```

AST · строки 322–348

```
324 Если (bRevertUnchangedFilesOnly)
326   Перебор — for (const TPair<FChangelistTreeItemPtr, TSharedRef<FRevertTableRowState>>& Pair : ListViewItemState)
328     Если (!Pair.Value->bIsModified)
330       Вызывает OutPackagesToRevert.Add(Pair.Value->PackageName)
334 Иначе
336   Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItemSource)
338     Если (static_cast<IFileViewTreeItem*>(Item.Get())->GetCheckBoxState() == ECheckBoxState::Checked)
340       Объявляет — const TSharedRef<FRevertTableRowState>* State = ListViewItemState.Find(Item);
341       Если (ensure(State))
343         Вызывает OutPackagesToRevert.Add((*State)->PackageName)
```

<a id="sym-1102873"></a>

## SSourceControlRevertWidget::GetResult

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 351 · function

```
ERevertResults SSourceControlRevertWidget::GetResult()
```

AST · строки 351–354

```
353 Возвращает DialogResult
```

<a id="sym-1102874"></a>

## SSourceControlRevertWidget::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 357 · function

```
EColumnSortMode::Type SSourceControlRevertWidget::GetColumnSortMode(FName ColumnId) const
```

AST · строки 357–365

```
359 Если (SortByColumn != ColumnId)
361   Возвращает EColumnSortMode::None
364 Возвращает SortMode
```

<a id="sym-1102875"></a>

## SSourceControlRevertWidget::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 367 · function

```
void SSourceControlRevertWidget::OnColumnSortModeChanged(EColumnSortPriority::Type SortPriority,const FName & ColumnId,EColumnSortMode::Type InSortMode)
```

AST · строки 367–374

```
369 Записывает в SortByColumn значение ColumnId
370 Записывает в SortMode значение InSortMode
372 Вызывает SortListViewItemSource()
373 Вызывает RevertListView->RequestListRefresh()
```

<a id="sym-1102876"></a>

## SSourceControlRevertWidget::GetIconColumnContentVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 376 · function

```
EVisibility SSourceControlRevertWidget::GetIconColumnContentVisibility() const
```

AST · строки 376–380

```
379 Возвращает GetColumnSortMode(SourceControlFileViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102877"></a>

## SSourceControlRevertWidget::OnGenerateRowForList

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 382 · function

```
TSharedRef<ITableRow> SSourceControlRevertWidget::OnGenerateRowForList(FChangelistTreeItemPtr ListItemPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 382–404

```
384 Объявляет — TSharedRef<FRevertTableRowState> State = ListViewItemState.FindChecked(ListItemPtr);
386 Выбор ветви — switch (ListItemPtr->GetTreeItemType())
388   Ветка IChangelistTreeItem::File
389     Возвращает SNew(SSourceControlRevertRow<SFileTableRow>, OwnerTable) .IsEnabled(this, &SSourceControlRevertWidget::OnGetItemsEnabled) .TreeItemToVisualize(ListItemPtr) .IsModified(State->bIsModified) .ShowingContentVersePath(bShowingContentVersePath)
394   Ветка IChangelistTreeItem::OfflineFile
395     Возвращает SNew(SSourceControlRevertRow<SOfflineFileTableRow>, OwnerTable) .IsEnabled(this, &SSourceControlRevertWidget::OnGetItemsEnabled) .TreeItemToVisualize(ListItemPtr) .IsModified(State->bIsModified) .ShowingContentVersePath(bShowingContentVersePath)
400   Ветка default
401     Вызывает checkNoEntry()
402     Возвращает SNew(STableRow<TSharedPtr<FChangelistTreeItemPtr>>, OwnerTable)
```

<a id="sym-1102878"></a>

## SSourceControlRevertWidget::OKClicked

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 407 · function

```
FReply SSourceControlRevertWidget::OKClicked()
```

AST · строки 407–413

```
409 Записывает в DialogResult значение ERevertResults::Accepted
410 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
412 Возвращает FReply::Handled()
```

<a id="sym-1102879"></a>

## SSourceControlRevertWidget::IsOKEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 415 · function

```
bool SSourceControlRevertWidget::IsOKEnabled() const
```

AST · строки 415–439

```
417 Если (bRevertUnchangedFilesOnly)
419   Перебор — for (const TPair<FChangelistTreeItemPtr, TSharedRef<FRevertTableRowState>>& Pair : ListViewItemState)
421     Если (!Pair.Value->bIsModified)
423       Возвращает true
427 Иначе
429   Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItemSource)
431     Если (static_cast<IFileViewTreeItem*>(Item.Get())->GetCheckBoxState() == ECheckBoxState::Checked)
433       Возвращает true
438 Возвращает false
```

<a id="sym-1102880"></a>

## SSourceControlRevertWidget::GetOkText

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 441 · function

```
FText SSourceControlRevertWidget::GetOkText() const
```

AST · строки 441–449

```
443 Если (bRevertUnchangedFilesOnly)
445   Возвращает LOCTEXT("RevertUnchangedButton", "Revert Unchanged")
448 Возвращает LOCTEXT("RevertButton", "Revert Selected")
```

<a id="sym-1102881"></a>

## SSourceControlRevertWidget::CancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 452 · function

```
FReply SSourceControlRevertWidget::CancelClicked()
```

AST · строки 452–458

```
454 Записывает в DialogResult значение ERevertResults::Canceled
455 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
457 Возвращает FReply::Handled()
```

<a id="sym-1102882"></a>

## SSourceControlRevertWidget::RevertUnchangedToggled

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 461 · function

```
void SSourceControlRevertWidget::RevertUnchangedToggled(const ECheckBoxState NewCheckedState)
```

AST · строки 461–464

```
463 Записывает в bRevertUnchangedFilesOnly значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-1102883"></a>

## SSourceControlRevertWidget::OnGetColumnHeaderState

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 466 · function

```
ECheckBoxState SSourceControlRevertWidget::OnGetColumnHeaderState() const
```

AST · строки 466–492

```
468 Объявляет — int32 NumChecked = 0;
469 Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItemSource)
471   Выбор ветви — switch (static_cast<IFileViewTreeItem*>(Item.Get())->GetCheckBoxState())
473     Ветка ECheckBoxState::Checked
474       Операция — ++NumChecked
475       Выходит из ближайшего цикла или switch — break;
476     Ветка ECheckBoxState::Undetermined
477       Возвращает ECheckBoxState::Undetermined
481 Если (NumChecked == 0)
483   Возвращает ECheckBoxState::Unchecked
486 Если (NumChecked == ListViewItemSource.Num())
488   Возвращает ECheckBoxState::Checked
491 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1102884"></a>

## SSourceControlRevertWidget::ColumnHeaderClicked

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 498 · function

```
void SSourceControlRevertWidget::ColumnHeaderClicked(const ECheckBoxState NewCheckedState)
```

AST · строки 498–504

```
500 Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItemSource)
502   Вызывает static_cast<IFileViewTreeItem*>(Item.Get())->SetCheckBoxState(NewCheckedState)
```

<a id="sym-1102885"></a>

## SSourceControlRevertWidget::InitializeListViewItemSource

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 507 · function

```
void SSourceControlRevertWidget::InitializeListViewItemSource(const TArray<FString> & PackagesToRevert)
```

AST · строки 507–561

```
509 Объявляет — const bool bRevertUnsaved = IsRevertUnsavedEnabled();
511 Объявляет — TArray<FString> PackageFilenames = SourceControlHelpers::PackageFilenames(PackagesToRevert);
514 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
515 Вызывает UpdateStatusOperation->SetUpdateModifiedState(true)
516 Вызывает ISourceControlModule::Get().GetProvider().Execute(UpdateStatusOperation, PackageFilenames)
519 Объявляет — TArray<FSourceControlStateRef> SourceControlStates;
520 Если (ISourceControlModule::Get().GetProvider().GetState(PackageFilenames, SourceControlStates, EStateCacheUsage::Use))
522   Вызывает ListViewItemSource.Reserve(SourceControlStates.Num())
523   Перебор — for (const FSourceControlStateRef& SourceControlState : SourceControlStates)
525     Объявляет — FString PackageName;
526     Если (ensure(FPackageName::TryConvertFilenameToLongPackageName(SourceControlState->GetFilename(), PackageName)))
528       Объявляет — const FChangelistTreeItemPtr& ListViewItem = ListViewItemSource.Add_GetRef(MakeShared<FFileTreeItem>(SourceControlState));
530       Объявляет — bool bIsModified = SourceControlState->IsModified();
531       Если (bRevertUnsaved && !bIsModified)
533         Если (UPackage* Package = FindPackage(nullptr, *PackageName))
536           Записывает в bIsModified значение Package->IsDirty()
540       Вызывает ListViewItemState.Emplace(ListViewItem, MakeShared<FRevertTableRowState>(PackageName, bIsModified))
544 Иначе
544   Если (bRevertUnsaved)
546     Вызывает ListViewItemSource.Reserve(PackagesToRevert.Num())
547     Цикл — for (int32 Index = 0; Index < PackagesToRevert.Num(); ++Index)
549       Объявляет — const FChangelistTreeItemPtr& ListViewItem = ListViewItemSource.Add_GetRef(MakeShared<FOfflineFileTreeItem>(PackageFilenames[Index]));
551       Объявляет — bool bIsModified = false;
552       Если (UPackage* Package = FindPackage(nullptr, *PackagesToRevert[Index]))
555         Записывает в bIsModified значение Package->IsDirty()
558       Вызывает ListViewItemState.Emplace(ListViewItem, MakeShared<FRevertTableRowState>(PackagesToRevert[Index], bIsModified))
```

<a id="sym-1102886"></a>

## SSourceControlRevertWidget::SortListViewItemSource

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 563 · function

```
void SSourceControlRevertWidget::SortListViewItemSource()
```

AST · строки 563–577

```
565 Объявляет — TFunction<bool(const IFileViewTreeItem&, const IFileViewTreeItem&)> SortPredicate = SourceControlFileViewColumn::GetSortPredicate( SortMode, SortByColumn, bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default);
567 Если (SortPredicate)
569   Вызывает Algo::SortBy( ListViewItemSource, [](const FChangelistTreeItemPtr& ListViewItem) -> const IFileViewTreeItem& { return static_cast<IFileViewTreeItem&>(*ListViewItem); }, SortPredicate)
```

<a id="sym-1102887"></a>

## SSourceControlRevertWidget::SortListViewItemSource::__anona5f7007f0102

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 572 · function

```
const IFileViewTreeItem & SSourceControlRevertWidget::SortListViewItemSource::__anona5f7007f0102(const FChangelistTreeItemPtr& ListViewItem)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — []
573 Возвращает static_cast<IFileViewTreeItem&>(*ListViewItem)
```

<a id="sym-1102888"></a>

## SSourceControlRevertWidget::OnGetItemsEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 580 · function

```
bool SSourceControlRevertWidget::OnGetItemsEnabled() const
```

Возвращает результат применения оператора ! к bRevertUnchangedFilesOnly.

AST · строки 580–583

```
582 Возвращает !bRevertUnchangedFilesOnly
```

<a id="sym-1102889"></a>

## FSourceControlWindows::PromptForRevert

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 606 · function

```
bool FSourceControlWindows::PromptForRevert(const TArray<FString> & InPackageNames,bool bInReloadWorld)
```

AST · строки 606–689

```
608 Объявляет — bool bReverted = false;
610 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
613 Объявляет — TArray<FString> InitialPackagesToRevert;
614 Цикл — for ( TArray<FString>::TConstIterator PackageIter( InPackageNames ); PackageIter; ++PackageIter )
616   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SourceControlHelpers::PackageFilename(*PackageIter), EStateCacheUsage::Use);
617   Если ( SourceControlState.IsValid() && SourceControlState->CanRevert() )
619     Вызывает InitialPackagesToRevert.Add( *PackageIter )
621   Иначе
621     Если ( IsRevertUnsavedEnabled() )
623       Если (UPackage* Package = FindPackage(NULL, **PackageIter))
625         Если (Package->IsDirty())
627           Вызывает InitialPackagesToRevert.Add(*PackageIter)
634 Если (InitialPackagesToRevert.Num() > 0)
636   Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title( NSLOCTEXT("SourceControl.RevertWindow", "Title", "Revert Files") ) .ClientSize(FVector2D(640.0f, 492.0f)) .SupportsMinimize(false) .SupportsMaximize(false);
642   Объявляет — TSharedRef<SSourceControlRevertWidget> SourceControlWidget = SNew(SSourceControlRevertWidget) .ParentWindow(NewWindow) .PackagesToRevert(InitialPackagesToRevert);
647   Вызывает NewWindow->SetContent(SourceControlWidget)
649   Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, NULL)
652   Если ( SourceControlWidget->GetResult() == ERevertResults::Accepted)
654     Объявляет — TArray<FString> FinalPackagesToRevert;
655     Вызывает SourceControlWidget->GetPackagesToRevert(FinalPackagesToRevert)
657     Если ( IsRevertUnsavedEnabled() )
661       Объявляет — TArray<UPackage*> FinalPackagesToSave;
662       Перебор — for (const FString& PackageName : FinalPackagesToRevert)
664         Если (UPackage* Package = FindPackage(NULL, *PackageName))
666           Если (Package->IsDirty())
668             Вызывает FinalPackagesToSave.Add(Package)
673       Если (FinalPackagesToSave.Num() > 0)
675         Вызывает UEditorLoadingAndSavingUtils::SavePackages(FinalPackagesToSave, /*bOnlyDirty=*/false)
679     Если (FinalPackagesToRevert.Num() > 0)
681       Вызывает SourceControlHelpers::RevertAndReloadPackages(FinalPackagesToRevert, /*bRevertAll=*/false, /*bReloadWorld=*/bInReloadWorld)
683       Записывает в bReverted значение true
688 Возвращает bReverted
```

<a id="sym-1102890"></a>

## FSourceControlWindows::RevertAllChangesAndReloadWorld

Source/Editor/SourceControlWindows/Private/SSourceControlRevert.cpp, строка 691 · function

```
bool FSourceControlWindows::RevertAllChangesAndReloadWorld()
```

Возвращает результат SourceControlHelpers::RevertAllChangesAndReloadWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает SourceControlHelpers::RevertAllChangesAndReloadWorld()
```

<a id="sym-1102891"></a>

## TryToVirtualizeFilesToSubmit

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 46 · function

```
bool TryToVirtualizeFilesToSubmit(const TArray<FString> & FilesToSubmit,FText & Description,FText & OutFailureMsg)
```

AST · строки 46–67

```
48 Объявляет — using namespace UE::Virtualization;
50 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
51 Если (!System.IsEnabled())
53   Возвращает true
56 Объявляет — TArray<FSourceControlStateRef> FileStates;
58 Если (ISourceControlModule::Get().GetProvider().GetState(FilesToSubmit, FileStates, EStateCacheUsage::Use) == ECommandResult::Succeeded)
60   Возвращает TryToVirtualizeFilesToSubmit(FileStates, Description, OutFailureMsg)
62 Иначе
64   Записывает в OutFailureMsg значение LOCTEXT("SCC_VA_GetStateFailed", "Failed to resolve the file states from revision control!")
65   Возвращает false
```

<a id="sym-1102892"></a>

## TryToVirtualizeFilesToSubmit

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 69 · function

```
bool TryToVirtualizeFilesToSubmit(const TArray<FSourceControlStateRef> & FileStates,FText & Description,FText & OutFailureMsg)
```

AST с фрагментами · строки 69–147

```
71 Объявляет — using namespace UE::Virtualization;
73 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
74 Если (!System.IsEnabled())
76   Возвращает true
79 Объявляет — TArray<FString> FilesToSubmit;
81 Вызывает FilesToSubmit.Reserve(FileStates.Num())
82 Перебор — for (const FSourceControlStateRef& State : FileStates)
84   Если (State->IsDeleted())
86     Вызывает UE_LOGF(LogVirtualization, Verbose, "Ignoring package marked for delete '%ls'", *State->GetFilename())
87     Переходит к следующей итерации — continue;
90   Если (State->IsIgnored())
92     Вызывает UE_LOGF(LogVirtualization, Verbose, "Ignoring package marked for ignore '%ls'", *State->GetFilename())
93     Переходит к следующей итерации — continue;
96   Вызывает FilesToSubmit.Add(State->GetFilename())
101 Объявляет — TArray<FText> PayloadErrors;
102 Объявляет — TArray<FText> DescriptionTags;
104 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ISourceControlModule::Get().GetOnPreSubmitFinalize().Broadcast(FilesToSubmit, DescriptionTags, PayloadErrors);
106 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
109 Объявляет — EVirtualizationOptions VirtualizationOptions = EVirtualizationOptions::None;
111 Объявляет — FVirtualizationResult Result = System.TryVirtualizePackages(FilesToSubmit, VirtualizationOptions);
112 Если (Result.WasSuccessful())
114   Объявляет — FTextBuilder NewDescription;
115   Вызывает NewDescription.AppendLine(Description)
117   Перебор — for (const FText& Line : Result.DescriptionTags)
119     Вызывает NewDescription.AppendLine(Line)
122   Записывает в Description значение NewDescription.ToText()
124   Возвращает true
126 Иначе
126   Если (System.AllowSubmitIfVirtualizationFailed())
128     Перебор — for (const FText& Error : Result.Errors)
130       Вызывает FMessageLog("SourceControl").Warning(Error)
134     Возвращает true
136   Иначе
138     Перебор — for (const FText& Error : Result.Errors)
140       Вызывает FMessageLog("SourceControl").Error(Error)
143     Записывает в OutFailureMsg значение LOCTEXT("SCC_Virtualization_Failed", "Failed to virtualize the files being submitted!")
145     Возвращает false
```

<a id="sym-1102893"></a>

## SSourceControlSubmitWidget::~SSourceControlSubmitWidget

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 150 · function

```
SSourceControlSubmitWidget::~SSourceControlSubmitWidget()
```

AST · строки 150–154

```
153 Записывает в GSavedChangeListDescription значение ChangeListDescriptionTextCtrl->GetText()
```

<a id="sym-1102894"></a>

## SSourceControlSubmitWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 156 · function

```
void SSourceControlSubmitWidget::Construct(const FArguments & InArgs)
```

AST · строки 156–571

```
158 Записывает в ParentFrame значение InArgs._ParentWindow.Get()
159 Записывает в SortByColumn значение SourceControlFileViewColumn::Name::Id()
160 Записывает в SortMode значение EColumnSortMode::Ascending
161 Если (!InArgs._Description.Get().IsEmpty())
164   Записывает в GSavedChangeListDescription значение InArgs._Description.Get()
166 Записывает в bAllowSubmit значение InArgs._AllowSubmit.Get()
167 Записывает в bAllowDiffAgainstDepot значение InArgs._AllowDiffAgainstDepot.Get()
169 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
171 Объявляет — const bool bDescriptionIsReadOnly = !InArgs._AllowDescriptionChange.Get();
172 Объявляет — const bool bAllowUncheckFiles = InArgs._AllowUncheckFiles.Get();
173 Объявляет — const bool bAllowKeepCheckedOut = InArgs._AllowKeepCheckedOut.Get();
174 Объявляет — const bool bShowChangelistValidation = !InArgs._ChangeValidationResult.Get().IsEmpty();
175 Объявляет — const bool bAllowSaveAndClose = InArgs._AllowSaveAndClose.Get();
177 Перебор — for (const auto& Item : InArgs._Items.Get())
179   Вызывает ListViewItems.Add(MakeShared<FFileTreeItem>(Item))
182 Если (CanCheckOut() && !bAllowUncheckFiles)
184   Перебор — for (const auto& Item : InArgs._Items.Get())
186     Если (Item->IsCheckedOutOther() && !Item->CanCheckout())
188       Вызывает CheckedOutByOther.Add(Item)
193 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow);
195 Если (bAllowUncheckFiles)
197   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::CheckBox::Id()) [ SNew(SBox) .Padding(FMargin(6.0f, 3.0f, 6.0f, 3.0f)) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SSourceControlSubmitWidget::GetToggleSelectedState) .OnCheckStateChanged(this, &SSourceControlSubmitWidget::OnToggleSelectedCheckBox) ] ] .FixedWidth(38.0f) )
213 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Icon::Id()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1.0f, 0.0f) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSourceControlSubmitWidget::GetIconColumnContentVisibility) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon")) ] ] ] .DefaultTooltip(SourceControlFileViewColumn::Icon::GetToolTipText()) .SortMode(this, &SSourceControlSubmitWidget::GetColumnSortMode, SourceControlFileViewColumn::Icon::Id()) .OnSort(this, &SSourceControlSubmitWidget::OnColumnSortModeChanged) .FillSized(18.0f) .HeaderContentPadding(FMargin(0.0f)) )
240 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Name::Id()) .DefaultLabel(LOCTEXT("AssetColumnLabel", "Asset")) .DefaultTooltip(SourceControlFileViewColumn::Name::GetToolTipText()) .SortMode(this, &SSourceControlSubmitWidget::GetColumnSortMode, SourceControlFileViewColumn::Name::Id()) .OnSort(this, &SSourceControlSubmitWidget::OnColumnSortModeChanged) .FillWidth(5.0f) )
249 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Path::Id()) .DefaultLabel(LOCTEXT("FileColumnLabel", "File")) .DefaultTooltip(SourceControlFileViewColumn::Path::GetToolTipText()) .SortMode(this, &SSourceControlSubmitWidget::GetColumnSortMode, SourceControlFileViewColumn::Path::Id()) .OnSort(this, &SSourceControlSubmitWidget::OnColumnSortModeChanged) .FillWidth(7.0f) )
258 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SourceControlFileViewColumn::Type::Id()) .DefaultLabel(SourceControlFileViewColumn::Type::GetDisplayText()) .DefaultTooltip(SourceControlFileViewColumn::Type::GetToolTipText()) .SortMode(this, &SSourceControlSubmitWidget::GetColumnSortMode, SourceControlFileViewColumn::Type::Id()) .OnSort(this, &SSourceControlSubmitWidget::OnColumnSortModeChanged) .FillWidth(1.0f) )
267 Объявляет — TSharedPtr<SVerticalBox> Contents;
269 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(Contents, SVerticalBox) ] ]
279 Операция — Contents->AddSlot() .AutoHeight() .Padding(5) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.SubmitPanel", "ChangeListDesc", "Description")) ]
287 Операция — Contents->AddSlot() .FillHeight(0.4f) .Padding(FMargin(5, 0, 5, 5)) [ SAssignNew(ChangeListDescriptionTextCtrl, SMultiLineEditableTextBox) .SelectAllTextWhenFocused(!bDescriptionIsReadOnly) .Text(GSavedChangeListDescription) .AutoWrapText(true) .IsReadOnly(bDescriptionIsReadOnly) ]
298 Операция — Contents->AddSlot() .Padding(FMargin(5, 0)) .FillHeight(1.f) [ SNew(SBorder) [ SAssignNew(ListView, SListView<FChangelistTreeItemPtr>) .ListItemsSource(&ListViewItems) .OnGenerateRow(this, &SSourceControlSubmitWidget::OnGenerateRowForList) .OnContextMenuOpening(this, &SSourceControlSubmitWidget::OnCreateContextMenu) .OnMouseButtonDoubleClick(this, &SSourceControlSubmitWidget::OnDiffAgainstDepotSelected) .HeaderRow(HeaderRowWidget) .SelectionMode(ESelectionMode::Multi) ] ]
314 Если (!bDescriptionIsReadOnly)
316   Операция — Contents->AddSlot() .AutoHeight() .Padding(FMargin(5, 5, 5, 0)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility_Lambda( [this]() { if (IsWarningPanelVisible() == EVisibility::Visible) { return IsDescriptionWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed; } else { return EVisibility::Collapsed; } } ) .Padding(5) [ SNew(SErrorText) .ErrorText(NSLOCTEXT("SourceControl.SubmitPanel", "ChangeListDescWarning", "Description is required to submit")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility_Lambda( [this]() { if (IsWarningPanelVisible() == EVisibility::Visible) { return IsValidationWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed; } else { return EVisibility::Collapsed; } } ) .Padding(5) [ SNew(SErrorText) .ErrorText(NSLOCTEXT("SourceControl.SubmitPanel", "ChangeListErrorWarning", "Errors need to be fixed to submit")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility_Lambda( [this]() { if (IsWarningPanelVisible() == EVisibility::Visible) { return IsCheckoutWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed; } else { return EVisibility::Collapsed; } } ) .Padding(5) [ SNew(SErrorText) .ErrorText(NSLOCTEXT("SourceControl.SubmitPanel", "ChangeListCheckedOutWarning", "Checkouts by other users need to be cleared to submit")) ] ] ]
393 Если (bShowChangelistValidation)
395   Объявляет — const FString ChangelistResultText = InArgs._ChangeValidationResult.Get();
396   Объявляет — const FString ChangelistResultWarningsText = InArgs._ChangeValidationWarnings.Get();
397   Объявляет — const FString ChangelistResultErrorsText = InArgs._ChangeValidationErrors.Get();
399   Объявляет — const FName ChangelistSuccessIconName = TEXT("Icons.SuccessWithColor.Large");
400   Объявляет — const FName ChangelistWarningsIconName = TEXT("Icons.WarningWithColor.Large");
401   Объявляет — const FName ChangelistErrorsIconName = TEXT("Icons.ErrorWithColor.Large");
403   Если (ChangelistResultWarningsText.IsEmpty() && ChangelistResultErrorsText.IsEmpty())
405     Операция — Contents->AddSlot() .AutoHeight() .Padding(FMargin(5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ChangelistSuccessIconName)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(ChangelistResultText)) .AutoWrapText(true) .IsReadOnly(true) ] ]
427   Иначе
429     Операция — Contents->AddSlot() .AutoHeight() .Padding(FMargin(5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(ChangelistResultText)) .AutoWrapText(true) .IsReadOnly(true) ] ]
443     Если (!ChangelistResultErrorsText.IsEmpty())
445       Операция — Contents->AddSlot() .FillHeight(1.f) .Padding(FMargin(5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ChangelistErrorsIconName)) ] +SHorizontalBox::Slot() [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(ChangelistResultErrorsText)) .AutoWrapText(true) .IsReadOnly(true) ] ]
467     Если (!ChangelistResultWarningsText.IsEmpty())
469       Операция — Contents->AddSlot() .FillHeight(1.f) .Padding(FMargin(5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ChangelistWarningsIconName)) ] +SHorizontalBox::Slot() [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(ChangelistResultWarningsText)) .AutoWrapText(true) .IsReadOnly(true) ] ]
493 Если (bAllowKeepCheckedOut)
495   Операция — Contents->AddSlot() .AutoHeight() .Padding(5) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(SCheckBox) .OnCheckStateChanged( this, &SSourceControlSubmitWidget::OnCheckStateChanged_KeepCheckedOut) .IsChecked( this, &SSourceControlSubmitWidget::GetKeepCheckedOut ) .IsEnabled( this, &SSourceControlSubmitWidget::CanCheckOut ) [ SNew(STextBlock) .Text(NSLOCTEXT("SourceControl.SubmitPanel", "KeepCheckedOut", "Keep Files Checked Out") ) ] ] ]
516 Объявляет — const float AdditionalTopPadding = (bAllowKeepCheckedOut ? 0.0f : 5.0f);
518 Объявляет — TSharedPtr<SUniformGridPanel> SubmitSaveCancelButtonGrid;
519 Объявляет — int32 ButtonSlotId = 0;
521 Операция — Contents->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f, AdditionalTopPadding, 0.0f, 5.0f) [ SAssignNew(SubmitSaveCancelButtonGrid, SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(ButtonSlotId++, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("PrimaryButton")) .IsEnabled(this, &SSourceControlSubmitWidget::IsSubmitEnabled) .Text( NSLOCTEXT("SourceControl.SubmitPanel", "OKButton", "Submit") ) .OnClicked(this, &SSourceControlSubmitWidget::SubmitClicked) ] ]
543 Если (bAllowSaveAndClose)
545   Операция — SubmitSaveCancelButtonGrid->AddSlot(ButtonSlotId++, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(NSLOCTEXT("SourceControl.SubmitPanel", "Save", "Save")) .ToolTipText(NSLOCTEXT("SourceControl.SubmitPanel", "Save_Tooltip", "Save the description and close without submitting.")) .OnClicked(this, &SSourceControlSubmitWidget::SaveAndCloseClicked) ]
556 Операция — SubmitSaveCancelButtonGrid->AddSlot(ButtonSlotId++, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("SourceControl.SubmitPanel", "CancelButton", "Cancel") ) .OnClicked(this, &SSourceControlSubmitWidget::CancelClicked) ]
565 Вызывает RequestSort()
567 Записывает в DialogResult значение ESubmitResults::SUBMIT_CANCELED
568 Записывает в KeepCheckedOut значение ECheckBoxState::Unchecked
570 Вызывает ParentFrame.Pin()->SetWidgetToFocusOnActivate(ChangeListDescriptionTextCtrl)
```

<a id="sym-1102895"></a>

## SSourceControlSubmitWidget::Construct::__anoncf77787b0102

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 327 · function

```
SSourceControlSubmitWidget::Construct::__anoncf77787b0102()
```

Лямбда AST · строки 327–336

```
326 Захват лямбды — [this]
328 Если (IsWarningPanelVisible() == EVisibility::Visible)
330   Возвращает IsDescriptionWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed
332 Иначе
334   Возвращает EVisibility::Collapsed
```

<a id="sym-1102896"></a>

## SSourceControlSubmitWidget::Construct::__anoncf77787b0202

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 350 · function

```
SSourceControlSubmitWidget::Construct::__anoncf77787b0202()
```

Лямбда AST · строки 350–359

```
349 Захват лямбды — [this]
351 Если (IsWarningPanelVisible() == EVisibility::Visible)
353   Возвращает IsValidationWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed
355 Иначе
357   Возвращает EVisibility::Collapsed
```

<a id="sym-1102897"></a>

## SSourceControlSubmitWidget::Construct::__anoncf77787b0302

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 373 · function

```
SSourceControlSubmitWidget::Construct::__anoncf77787b0302()
```

Лямбда AST · строки 373–382

```
372 Захват лямбды — [this]
374 Если (IsWarningPanelVisible() == EVisibility::Visible)
376   Возвращает IsCheckoutWarningVisible() ? EVisibility::Visible : EVisibility::Collapsed
378 Иначе
380   Возвращает EVisibility::Collapsed
```

<a id="sym-1102898"></a>

## SSourceControlSubmitWidget::OnCreateContextMenu

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 574 · function

```
TSharedPtr<SWidget> SSourceControlSubmitWidget::OnCreateContextMenu()
```

AST · строки 574–640

```
576 Объявляет — static const FName MenuName = "SourceControl.SubmitContextMenu";
579 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
580 Если (!ToolMenus->IsMenuRegistered(MenuName))
582   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
584   Вызывает RegisteredMenu->AddSection("Source Control")
588 Объявляет — USourceControlSubmitWidgetContext* SourceControlSubmitWidgetContext = NewObject<USourceControlSubmitWidgetContext>();
589 Записывает в SourceControlSubmitWidgetContext->SubmitWidget значение SharedThis(this)
591 Объявляет — const auto& SelectedItems = ListView->GetSelectedItems();
592 Перебор — for (const FChangelistTreeItemPtr& SelectedItem : SelectedItems)
594   Объявляет — const FFileTreeItem* FileItem = GetFileItem(SelectedItem);
595   Если (FileItem != nullptr)
597     Объявляет — USourceControlSubmitWidgetContext::SelectedItem ItemInfo;
598     Записывает в ItemInfo.FileName значение FileItem->GetFileName().ToString()
600     Вызывает SourceControlSubmitWidgetContext->GetSelectedItems().Add(ItemInfo)
604 Объявляет — FToolMenuContext Context;
605 Вызывает Context.AddObject(SourceControlSubmitWidgetContext)
608 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
610 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
611 Если (SSourceControlSubmitWidget::CanDiffAgainstDepot())
613   Вызывает Section.AddMenuEntry( NAME_None, NSLOCTEXT("SourceControl.SubmitWindow.Menu", "DiffAgainstDepot", "Diff Against Depot"), NSLOCTEXT("SourceControl.SubmitWindow.Menu", "DiffAgainstDepotTooltip", "Look at differences between your version of the asset and that in revision control."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlSubmitWidget::OnDiffAgainstDepot), FCanExecuteAction::CreateSP(this, &SSourceControlSubmitWidget::CanDiffAgainstDepot) ) )
625 Если (AllowRevert())
627   Вызывает Section.AddMenuEntry( NAME_None, NSLOCTEXT("SourceControl.SubmitWindow.Menu", "Revert", "Revert"), NSLOCTEXT("SourceControl.SubmitWindow.Menu", "RevertTooltip", "Revert the selected assets to their original state from revision control."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Revert"), FUIAction( FExecuteAction::CreateSP(this, &SSourceControlSubmitWidget::OnRevert), FCanExecuteAction::CreateSP(this, &SSourceControlSubmitWidget::CanRevert) ) )
639 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-1102899"></a>

## SSourceControlSubmitWidget::CanDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 642 · function

```
bool SSourceControlSubmitWidget::CanDiffAgainstDepot() const
```

AST · строки 642–654

```
644 Объявляет — bool bCanDiff = false;
645 Если (bAllowDiffAgainstDepot)
647   Объявляет — const auto& SelectedItems = ListView->GetSelectedItems();
648   Если (SelectedItems.Num() == 1)
650     Записывает в bCanDiff значение GetFileItem(SelectedItems[0])->CanDiff()
653 Возвращает bCanDiff
```

<a id="sym-1102900"></a>

## SSourceControlSubmitWidget::OnDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 656 · function

```
void SSourceControlSubmitWidget::OnDiffAgainstDepot()
```

AST · строки 656–663

```
658 Объявляет — const auto& SelectedItems = ListView->GetSelectedItems();
659 Если (SelectedItems.Num() == 1)
661   Вызывает OnDiffAgainstDepotSelected(SelectedItems[0])
```

<a id="sym-1102901"></a>

## SSourceControlSubmitWidget::OnDiffAgainstDepotSelected

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 665 · function

```
void SSourceControlSubmitWidget::OnDiffAgainstDepotSelected(FChangelistTreeItemPtr InSelectedItem)
```

AST · строки 665–688

```
667 Если (bAllowDiffAgainstDepot)
669   Объявляет — FString PackageName;
670   Если (FPackageName::TryConvertFilenameToLongPackageName(GetFileItem(InSelectedItem)->GetFileName().ToString(), PackageName))
672     Объявляет — TArray<FAssetData> Assets;
673     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
674     Вызывает AssetRegistryModule.Get().GetAssetsByPackageName(*PackageName, Assets)
675     Если (Assets.Num() == 1)
677       Объявляет — const FAssetData& AssetData = Assets[0];
678       Объявляет — UObject* CurrentObject = AssetData.GetAsset();
679       Если (CurrentObject)
681         Объявляет — const FString AssetName = AssetData.AssetName.ToString();
682         Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
683         Вызывает AssetToolsModule.Get().DiffAgainstDepot(CurrentObject, PackageName, AssetName)
```

<a id="sym-1102902"></a>

## SSourceControlSubmitWidget::AllowRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 690 · function

```
bool SSourceControlSubmitWidget::AllowRevert() const
```

AST · строки 690–700

```
692 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.Revert.EnableFromSubmitWidget")))
694   Возвращает CVar->GetBool()
696 Иначе
698   Возвращает false
```

<a id="sym-1102903"></a>

## SSourceControlSubmitWidget::CanRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 702 · function

```
bool SSourceControlSubmitWidget::CanRevert() const
```

AST · строки 702–714

```
704 Объявляет — const auto& SelectedItems = ListView->GetSelectedItems();
705 Если (SelectedItems.Num() > 0)
707   Возвращает Algo::AllOf(SelectedItems, [](const FChangelistTreeItemPtr& SelectedItem) { return GetFileItem(SelectedItem)->CanRevert(); } )
713 Возвращает false
```

<a id="sym-1102904"></a>

## SSourceControlSubmitWidget::CanRevert::__anoncf77787b0402

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 708 · function

```
SSourceControlSubmitWidget::CanRevert::__anoncf77787b0402(const FChangelistTreeItemPtr& SelectedItem)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — []
709 Возвращает GetFileItem(SelectedItem)->CanRevert()
```

<a id="sym-1102905"></a>

## SSourceControlSubmitWidget::OnRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 716 · function

```
void SSourceControlSubmitWidget::OnRevert()
```

AST · строки 716–782

```
718 Объявляет — const auto& SelectedItems = ListView->GetSelectedItems();
719 Если (SelectedItems.Num() < 1)
721   Завершает вызов без значения
724 Объявляет — auto RemoveItemsFromListView = [this](const TSet<FString>& ItemsToRemove) { ListViewItems.RemoveAll([&ItemsToRemove](const FChangelistTreeItemPtr& ListViewItem) -> bool { const FString FilePath = GetFileItem(ListViewItem)->GetFileName().ToString(); return ItemsToRemove.Contains(FilePath); } ); CheckedOutByOther.RemoveAll([&ItemsToRemove](const FSourceControlStateRef& StateItem) -> bool { const FString& FilePath = StateItem->GetFilename(); return ItemsToRemove.Contains(FilePath); } ); };
741 Объявляет — TArray<FString> PackagesToRevert;
742 Объявляет — TArray<FString> FilesToRevert;
743 Перебор — for (const FChangelistTreeItemPtr& SelectedItem : SelectedItems)
745   Объявляет — const FFileTreeItem* FileItem = GetFileItem(SelectedItem);
746   Если (FPackageName::IsPackageFilename(FileItem->GetFileName().ToString()))
748     Вызывает PackagesToRevert.Add(FileItem->GetFileName().ToString())
750   Иначе
752     Вызывает FilesToRevert.Add(FileItem->GetFileName().ToString())
757 Объявляет — bool bAnyReverted = false;
758 Если (PackagesToRevert.Num() > 0)
760   Записывает в bAnyReverted значение SourceControlHelpers::RevertAndReloadPackages(PackagesToRevert, /*bRevertAll=*/false, /*bReloadWorld=*/true)
761   Вызывает RemoveItemsFromListView(TSet<FString>(PackagesToRevert))
763 Если (FilesToRevert.Num() > 0)
765   Обновляет bAnyReverted операцией |= с SourceControlHelpers::RevertFiles(FilesToRevert)
766   Вызывает RemoveItemsFromListView(TSet<FString>(FilesToRevert))
769 Если (bAnyReverted)
771   Если (ListViewItems.IsEmpty())
773     Записывает в DialogResult значение ESubmitResults::SUBMIT_CANCELED
774     Вызывает ParentFrame.Pin()->RequestDestroyWindow()
776   Иначе
778     Вызывает ListView->RebuildList()
```

<a id="sym-1102906"></a>

## SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 725 · function

```
SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502(const TSet<FString>& ItemsToRemove)
```

Лямбда AST · строки 725–739

```
724 Захват лямбды — [this]
726 Вызывает ListViewItems.RemoveAll([&ItemsToRemove](const FChangelistTreeItemPtr& ListViewItem) -> bool { const FString FilePath = GetFileItem(ListViewItem)->GetFileName().ToString(); return ItemsToRemove.Contains(FilePath); } )
733 Вызывает CheckedOutByOther.RemoveAll([&ItemsToRemove](const FSourceControlStateRef& StateItem) -> bool { const FString& FilePath = StateItem->GetFilename(); return ItemsToRemove.Contains(FilePath); } )
```

<a id="sym-1102907"></a>

## SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502::__anoncf77787b0602

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 727 · function

```
bool SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502::__anoncf77787b0602(const FChangelistTreeItemPtr& ListViewItem)
```

Лямбда AST · строки 727–730

```
726 Захват лямбды — [&ItemsToRemove]
728 Объявляет — const FString FilePath = GetFileItem(ListViewItem)->GetFileName().ToString();
729 Возвращает ItemsToRemove.Contains(FilePath)
```

<a id="sym-1102908"></a>

## SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502::__anoncf77787b0702

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 734 · function

```
bool SSourceControlSubmitWidget::OnRevert::__anoncf77787b0502::__anoncf77787b0702(const FSourceControlStateRef& StateItem)
```

Лямбда AST · строки 734–737

```
733 Захват лямбды — [&ItemsToRemove]
735 Объявляет — const FString& FilePath = StateItem->GetFilename();
736 Возвращает ItemsToRemove.Contains(FilePath)
```

<a id="sym-1102909"></a>

## SSourceControlSubmitWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 784 · function

```
FReply SSourceControlSubmitWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 784–793

```
787 Если (InKeyEvent.GetKey() == EKeys::Escape)
789   Возвращает CancelClicked()
792 Возвращает FReply::Unhandled()
```

<a id="sym-1102910"></a>

## SSourceControlSubmitWidget::Tick

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 795 · function

```
void SSourceControlSubmitWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 795–819

```
797 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
799 Вызывает ISourceControlModule::Get().Tick()
801 Вызывает FTSTicker::GetCoreTicker().Tick(InDeltaTime)
804 Если (CheckedOutByOther.Num() > 0)
806   Цикл — for (int32 Index = 0; Index < CheckedOutByOther.Num(); /* */)
808     Объявляет — const FSourceControlStateRef& State = CheckedOutByOther[Index];
809     Если (State->IsCheckedOutOther() && !State->CanCheckout())
811       Операция — ++Index
813     Иначе
815       Вызывает CheckedOutByOther.RemoveAtSwap(Index)
```

<a id="sym-1102911"></a>

## SSourceControlSubmitWidget::GetToggleSelectedState

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 821 · function

```
ECheckBoxState SSourceControlSubmitWidget::GetToggleSelectedState() const
```

AST · строки 821–847

```
823 Объявляет — int32 NumChecked = 0;
824 Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItems)
826   Выбор ветви — switch (GetFileItem(Item)->GetCheckBoxState())
828     Ветка ECheckBoxState::Checked
829       Операция — ++NumChecked
830       Выходит из ближайшего цикла или switch — break;
831     Ветка ECheckBoxState::Undetermined
832       Возвращает ECheckBoxState::Undetermined
836 Если (NumChecked == 0)
838   Возвращает ECheckBoxState::Unchecked
841 Если (NumChecked == ListViewItems.Num())
843   Возвращает ECheckBoxState::Checked
846 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1102912"></a>

## SSourceControlSubmitWidget::OnToggleSelectedCheckBox

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 850 · function

```
void SSourceControlSubmitWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

AST · строки 850–858

```
852 Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItems)
854   Вызывает GetFileItem(Item)->SetCheckBoxState(InNewState)
857 Вызывает ListView->RequestListRefresh()
```

<a id="sym-1102913"></a>

## SSourceControlSubmitWidget::FillChangeListDescription

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 861 · function

```
void SSourceControlSubmitWidget::FillChangeListDescription(FChangeListDescription & OutDesc)
```

AST · строки 861–883

```
863 Записывает в OutDesc.Description значение ChangeListDescriptionTextCtrl->GetText()
865 Вызывает OutDesc.FilesForAdd.Empty()
866 Вызывает OutDesc.FilesForSubmit.Empty()
868 Перебор — for (const FChangelistTreeItemPtr& Item : ListViewItems)
870   Объявляет — const FFileTreeItem* FileItem = GetFileItem(Item);
871   Если (FileItem->GetCheckBoxState() == ECheckBoxState::Checked)
873     Если (FileItem->CanCheckIn())
875       Вызывает OutDesc.FilesForSubmit.Add(FileItem->GetFileName().ToString())
877     Иначе
877       Если (FileItem->NeedsAdding())
879         Вызывает OutDesc.FilesForAdd.Add(FileItem->GetFileName().ToString())
```

<a id="sym-1102914"></a>

## SSourceControlSubmitWidget::WantToKeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 886 · function

```
bool SSourceControlSubmitWidget::WantToKeepCheckedOut()
```

AST · строки 886–889

```
888 Возвращает KeepCheckedOut == ECheckBoxState::Checked ? true : false
```

<a id="sym-1102915"></a>

## SSourceControlSubmitWidget::ClearChangeListDescription

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 891 · function

```
void SSourceControlSubmitWidget::ClearChangeListDescription()
```

AST · строки 891–894

```
893 Вызывает ChangeListDescriptionTextCtrl->SetText(FText())
```

<a id="sym-1102916"></a>

## SSourceControlSubmitWidget::SubmitClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 896 · function

```
FReply SSourceControlSubmitWidget::SubmitClicked()
```

AST · строки 896–902

```
898 Записывает в DialogResult значение ESubmitResults::SUBMIT_ACCEPTED
899 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
901 Возвращает FReply::Handled()
```

<a id="sym-1102917"></a>

## SSourceControlSubmitWidget::CancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 904 · function

```
FReply SSourceControlSubmitWidget::CancelClicked()
```

AST · строки 904–910

```
906 Записывает в DialogResult значение ESubmitResults::SUBMIT_CANCELED
907 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
909 Возвращает FReply::Handled()
```

<a id="sym-1102918"></a>

## SSourceControlSubmitWidget::SaveAndCloseClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 912 · function

```
FReply SSourceControlSubmitWidget::SaveAndCloseClicked()
```

AST · строки 912–918

```
914 Записывает в DialogResult значение ESubmitResults::SUBMIT_SAVED
915 Вызывает ParentFrame.Pin()->RequestDestroyWindow()
917 Возвращает FReply::Handled()
```

<a id="sym-1102919"></a>

## SSourceControlSubmitWidget::IsSubmitEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 920 · function

```
bool SSourceControlSubmitWidget::IsSubmitEnabled() const
```

AST · строки 920–923

```
922 Возвращает bAllowSubmit && !ChangeListDescriptionTextCtrl->GetText().ToString().TrimStartAndEnd().IsEmpty() && ListViewItems.Num() > 0 && CheckedOutByOther.Num() == 0
```

<a id="sym-1102920"></a>

## SSourceControlSubmitWidget::IsWarningPanelVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 926 · function

```
EVisibility SSourceControlSubmitWidget::IsWarningPanelVisible() const
```

AST · строки 926–929

```
928 Возвращает IsSubmitEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1102921"></a>

## SSourceControlSubmitWidget::IsValidationWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 931 · function

```
bool SSourceControlSubmitWidget::IsValidationWarningVisible() const
```

AST · строки 931–935

```
933 Объявляет — const bool bValidationWarningVisible = !bAllowSubmit;
934 Возвращает bValidationWarningVisible
```

<a id="sym-1102922"></a>

## SSourceControlSubmitWidget::IsCheckoutWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 937 · function

```
bool SSourceControlSubmitWidget::IsCheckoutWarningVisible() const
```

AST · строки 937–942

```
939 Объявляет — const bool bValidationWarningVisible = IsValidationWarningVisible();
940 Объявляет — const bool bCheckoutWarningVisible = CheckedOutByOther.Num() > 0;
941 Возвращает bCheckoutWarningVisible && !bValidationWarningVisible
```

<a id="sym-1102923"></a>

## SSourceControlSubmitWidget::IsDescriptionWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 944 · function

```
bool SSourceControlSubmitWidget::IsDescriptionWarningVisible() const
```

AST · строки 944–950

```
946 Объявляет — const bool bValidationWarningVisible = IsValidationWarningVisible();
947 Объявляет — const bool bCheckoutWarningVisible = IsCheckoutWarningVisible();
948 Объявляет — const bool bDescriptionWarningVisible = ChangeListDescriptionTextCtrl->GetText().ToString().TrimStartAndEnd().IsEmpty();
949 Возвращает bDescriptionWarningVisible && !bValidationWarningVisible && !bCheckoutWarningVisible
```

<a id="sym-1102924"></a>

## SSourceControlSubmitWidget::OnCheckStateChanged_KeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 955 · function

```
void SSourceControlSubmitWidget::OnCheckStateChanged_KeepCheckedOut(ECheckBoxState InState)
```

Выполняет присваивание KeepCheckedOut из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 955–958

```
957 Записывает в KeepCheckedOut значение InState
```

<a id="sym-1102925"></a>

## SSourceControlSubmitWidget::GetKeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 961 · function

```
ECheckBoxState SSourceControlSubmitWidget::GetKeepCheckedOut() const
```

AST · строки 961–964

```
963 Возвращает KeepCheckedOut
```

<a id="sym-1102926"></a>

## SSourceControlSubmitWidget::CanCheckOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 967 · function

```
bool SSourceControlSubmitWidget::CanCheckOut() const
```

AST · строки 967–971

```
969 Объявляет — const ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
970 Возвращает SourceControlProvider.UsesCheckout()
```

<a id="sym-1102927"></a>

## SSourceControlSubmitWidget::OnGenerateRowForList

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 974 · function

```
TSharedRef<ITableRow> SSourceControlSubmitWidget::OnGenerateRowForList(FChangelistTreeItemPtr SubmitItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 974–979

```
976 Возвращает SNew(SFileTableRow, OwnerTable) .TreeItemToVisualize(SubmitItem) .PathFlags(bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default)
```

<a id="sym-1102928"></a>

## SSourceControlSubmitWidget::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 982 · function

```
EColumnSortMode::Type SSourceControlSubmitWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 982–990

```
984 Если (SortByColumn != ColumnId)
986   Возвращает EColumnSortMode::None
989 Возвращает SortMode
```

<a id="sym-1102929"></a>

## SSourceControlSubmitWidget::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 993 · function

```
void SSourceControlSubmitWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 993–999

```
995 Записывает в SortByColumn значение ColumnId
996 Записывает в SortMode значение InSortMode
998 Вызывает RequestSort()
```

<a id="sym-1102930"></a>

## SSourceControlSubmitWidget::GetIconColumnContentVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 1002 · function

```
EVisibility SSourceControlSubmitWidget::GetIconColumnContentVisibility() const
```

AST · строки 1002–1006

```
1005 Возвращает GetColumnSortMode(SourceControlFileViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1102931"></a>

## SSourceControlSubmitWidget::RequestSort

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 1009 · function

```
void SSourceControlSubmitWidget::RequestSort()
```

AST · строки 1009–1015

```
1012 Вызывает SortTree()
1014 Вызывает ListView->RequestListRefresh()
```

<a id="sym-1102932"></a>

## SSourceControlSubmitWidget::SortTree

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 1018 · function

```
void SSourceControlSubmitWidget::SortTree()
```

AST · строки 1018–1032

```
1020 Объявляет — TFunction<bool(const IFileViewTreeItem&, const IFileViewTreeItem&)> SortPredicate = SourceControlFileViewColumn::GetSortPredicate( SortMode, SortByColumn, bShowingContentVersePath ? SourceControlFileViewColumn::EPathFlags::ShowingVersePath : SourceControlFileViewColumn::EPathFlags::Default);
1022 Если (SortPredicate)
1024   Вызывает Algo::SortBy( ListViewItems, [](const FChangelistTreeItemPtr& ListViewItem) -> const IFileViewTreeItem& { return *GetFileItem(ListViewItem); }, SortPredicate)
```

<a id="sym-1102933"></a>

## SSourceControlSubmitWidget::SortTree::__anoncf77787b0802

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 1027 · function

```
const IFileViewTreeItem & SSourceControlSubmitWidget::SortTree::__anoncf77787b0802(const FChangelistTreeItemPtr& ListViewItem)
```

Лямбда AST · строки 1027–1029

```
1026 Захват лямбды — []
1028 Возвращает *GetFileItem(ListViewItem)
```

<a id="sym-1102934"></a>

## SSourceControlSubmitWidget::GetFileItem

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.cpp, строка 1034 · function

```
FFileTreeItem * SSourceControlSubmitWidget::GetFileItem(const FChangelistTreeItemPtr & ChangelistItem)
```

AST · строки 1034–1038

```
1036 Вызывает check(ChangelistItem->GetTreeItemType() == IChangelistTreeItem::File)
1037 Возвращает static_cast<FFileTreeItem*>(ChangelistItem.Get())
```

<a id="sym-1102935"></a>

## TryToVirtualizeFilesToSubmit

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 44 · prototype

```
bool TryToVirtualizeFilesToSubmit(const TArray<FString> & FilesToSubmit,FText & Description,FText & OutFailureMsg)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102891)

<a id="sym-1102936"></a>

## TryToVirtualizeFilesToSubmit

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 45 · prototype

```
bool TryToVirtualizeFilesToSubmit(const TArray<FSourceControlStateRef> & FileStates,FText & Description,FText & OutFailureMsg)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102892)

<a id="sym-1102937"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 47 · prototype

```
DECLARE_DELEGATE_OneParam(FSourceControlSaveChangelistDescription,const FText &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlSaveChangelistDescription,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1102938"></a>

## SSourceControlSubmitWidget::SLATE_BEGIN_ARGS

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 52 · function

```
SSourceControlSubmitWidget::SLATE_BEGIN_ARGS(SSourceControlSubmitWidget)
```

AST · строки 52–65

```
53 Инициализирует — : _ParentWindow() , _Items() , _Description() , _ChangeValidationResult() , _ChangeValidationWarnings() , _ChangeValidationErrors() , _AllowDescriptionChange(true) , _AllowUncheckFiles(true) , _AllowKeepCheckedOut(true) , _AllowSubmit(true) , _AllowSaveAndClose(false) , _AllowDiffAgainstDepot(true)
65 Пустое тело функции.
```

<a id="sym-1102939"></a>

## SSourceControlSubmitWidget::SLATE_ATTRIBUTE

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 67 · prototype

```
SSourceControlSubmitWidget::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1102940"></a>

## SSourceControlSubmitWidget::Construct

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 85 · prototype

```
void SSourceControlSubmitWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102894)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-1102941"></a>

## SSourceControlSubmitWidget::OnKeyDown

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 88 · prototype

```
FReply SSourceControlSubmitWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102909)

Комментарий исходника

```
Used to intercept Escape key press, and interpret it as cancel
```

<a id="sym-1102942"></a>

## SSourceControlSubmitWidget::Tick

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 91 · prototype

```
void SSourceControlSubmitWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102910)

Комментарий исходника

```
Used to tick the AssetDataCache via the SourceControlModule when the dialog is open to refresh asset names
```

<a id="sym-1102943"></a>

## SSourceControlSubmitWidget::GetResult

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 94 · function

```
ESubmitResults::Type SSourceControlSubmitWidget::GetResult()
```

AST · строки 94–94

```
94 Возвращает DialogResult
```

<a id="sym-1102944"></a>

## SSourceControlSubmitWidget::FillChangeListDescription

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 97 · prototype

```
void SSourceControlSubmitWidget::FillChangeListDescription(FChangeListDescription & OutDesc)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102913)

Комментарий исходника

```
Gets the requested files and the change list description
```

<a id="sym-1102945"></a>

## SSourceControlSubmitWidget::WantToKeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 100 · prototype

```
bool SSourceControlSubmitWidget::WantToKeepCheckedOut()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102914)

Комментарий исходника

```
Does the user want to keep the files checked out
```

<a id="sym-1102946"></a>

## SSourceControlSubmitWidget::ClearChangeListDescription

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 103 · prototype

```
void SSourceControlSubmitWidget::ClearChangeListDescription()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102915)

Комментарий исходника

```
Clears the current change list description
```

<a id="sym-1102947"></a>

## SSourceControlSubmitWidget::GetToggleSelectedState

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 110 · prototype

```
ECheckBoxState SSourceControlSubmitWidget::GetToggleSelectedState() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102911)

Комментарий исходника

```
@return the desired toggle state for the ToggleSelectedCheckBox.
Returns Unchecked, unless all of the selected items are Checked.
```

<a id="sym-1102948"></a>

## SSourceControlSubmitWidget::OnToggleSelectedCheckBox

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 116 · prototype

```
void SSourceControlSubmitWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102912)

Комментарий исходника

```
Toggles the highlighted items.
If no items are explicitly highlighted, toggles all items in the list.
```

<a id="sym-1102949"></a>

## SSourceControlSubmitWidget::SubmitClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 119 · prototype

```
FReply SSourceControlSubmitWidget::SubmitClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102916)

Комментарий исходника

```
Called when the settings of the dialog are to be accepted
```

<a id="sym-1102950"></a>

## SSourceControlSubmitWidget::CancelClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 122 · prototype

```
FReply SSourceControlSubmitWidget::CancelClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102917)

Комментарий исходника

```
Called when the settings of the dialog are to be ignored
```

<a id="sym-1102951"></a>

## SSourceControlSubmitWidget::SaveAndCloseClicked

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 125 · prototype

```
FReply SSourceControlSubmitWidget::SaveAndCloseClicked()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102918)

Комментарий исходника

```
Called when the user click the 'Save' button.
```

<a id="sym-1102952"></a>

## SSourceControlSubmitWidget::IsSubmitEnabled

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 128 · prototype

```
bool SSourceControlSubmitWidget::IsSubmitEnabled() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102919)

Комментарий исходника

```
Called to check if the submit button is enabled or not.
```

<a id="sym-1102953"></a>

## SSourceControlSubmitWidget::IsWarningPanelVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 131 · prototype

```
EVisibility SSourceControlSubmitWidget::IsWarningPanelVisible() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102920)

Комментарий исходника

```
Check if the warning panel should be visible.
```

<a id="sym-1102954"></a>

## SSourceControlSubmitWidget::IsValidationWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 134 · prototype

```
bool SSourceControlSubmitWidget::IsValidationWarningVisible() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102921)

Комментарий исходника

```
Check if the warning should be visible in the warning panel.
```

<a id="sym-1102955"></a>

## SSourceControlSubmitWidget::IsCheckoutWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 135 · prototype

```
bool SSourceControlSubmitWidget::IsCheckoutWarningVisible() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102922)

<a id="sym-1102956"></a>

## SSourceControlSubmitWidget::IsDescriptionWarningVisible

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 136 · prototype

```
bool SSourceControlSubmitWidget::IsDescriptionWarningVisible() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102923)

<a id="sym-1102957"></a>

## SSourceControlSubmitWidget::OnCheckStateChanged_KeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 139 · prototype

```
void SSourceControlSubmitWidget::OnCheckStateChanged_KeepCheckedOut(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102924)

Комментарий исходника

```
Called when the Keep checked out Checkbox is changed
```

<a id="sym-1102958"></a>

## SSourceControlSubmitWidget::GetKeepCheckedOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 142 · prototype

```
ECheckBoxState SSourceControlSubmitWidget::GetKeepCheckedOut() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102925)

Комментарий исходника

```
Get the current state of the Keep Checked Out checkbox
```

<a id="sym-1102959"></a>

## SSourceControlSubmitWidget::CanCheckOut

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 145 · prototype

```
bool SSourceControlSubmitWidget::CanCheckOut() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102926)

Комментарий исходника

```
Check if Provider can checkout files
```

<a id="sym-1102960"></a>

## SSourceControlSubmitWidget::OnGenerateRowForList

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 148 · prototype

```
TSharedRef<ITableRow> SSourceControlSubmitWidget::OnGenerateRowForList(FChangelistTreeItemPtr SubmitItemData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102927)

Комментарий исходника

```
Called by SListView to get a widget corresponding to the supplied item
```

<a id="sym-1102961"></a>

## SSourceControlSubmitWidget::GetColumnSortMode

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 158 · prototype

```
EColumnSortMode::Type SSourceControlSubmitWidget::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102928)

Комментарий исходника

```
Returns the current column sort mode (ascending or descending) if the ColumnId parameter matches the current
column to be sorted by, otherwise returns EColumnSortMode_None.

@param	ColumnId	Column ID to query sort mode for.

@return	The sort mode for the column, or EColumnSortMode_None if it is not known.
```

<a id="sym-1102962"></a>

## SSourceControlSubmitWidget::OnColumnSortModeChanged

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 166 · prototype

```
void SSourceControlSubmitWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102929)

Комментарий исходника

```
Callback for SHeaderRow::Column::OnSort, called when the column to sort by is changed.

@param	ColumnId	The new column to sort by
@param	InSortMode	The sort mode (ascending or descending)
```

<a id="sym-1102963"></a>

## SSourceControlSubmitWidget::GetIconColumnContentVisibility

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 168 · prototype

```
EVisibility SSourceControlSubmitWidget::GetIconColumnContentVisibility() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102930)

<a id="sym-1102964"></a>

## SSourceControlSubmitWidget::RequestSort

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 174 · prototype

```
void SSourceControlSubmitWidget::RequestSort()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102931)

Комментарий исходника

```
Requests that the source list data be sorted according to the current sort column and mode,
and refreshes the list view.
```

<a id="sym-1102965"></a>

## SSourceControlSubmitWidget::SortTree

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 179 · prototype

```
void SSourceControlSubmitWidget::SortTree()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102932)

Комментарий исходника

```
Sorts the source list data according to the current sort column and mode.
```

<a id="sym-1102966"></a>

## SSourceControlSubmitWidget::OnCreateContextMenu

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 181 · prototype

```
TSharedPtr<SWidget> SSourceControlSubmitWidget::OnCreateContextMenu()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102898)

<a id="sym-1102967"></a>

## SSourceControlSubmitWidget::CanDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 183 · prototype

```
bool SSourceControlSubmitWidget::CanDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102899)

<a id="sym-1102968"></a>

## SSourceControlSubmitWidget::OnDiffAgainstDepot

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 184 · prototype

```
void SSourceControlSubmitWidget::OnDiffAgainstDepot()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102900)

<a id="sym-1102969"></a>

## SSourceControlSubmitWidget::OnDiffAgainstDepotSelected

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 185 · prototype

```
void SSourceControlSubmitWidget::OnDiffAgainstDepotSelected(FChangelistTreeItemPtr InSelectedItem)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102901)

<a id="sym-1102970"></a>

## SSourceControlSubmitWidget::AllowRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 188 · prototype

```
bool SSourceControlSubmitWidget::AllowRevert() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102902)

Комментарий исходника

```
Called to check whether the selected files in the ListView can be reverted
```

<a id="sym-1102971"></a>

## SSourceControlSubmitWidget::CanRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 189 · prototype

```
bool SSourceControlSubmitWidget::CanRevert() const
```

[Разбор связанной реализации](symbols-1103.md#sym-1102903)

<a id="sym-1102972"></a>

## SSourceControlSubmitWidget::OnRevert

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 192 · prototype

```
void SSourceControlSubmitWidget::OnRevert()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102905)

Комментарий исходника

```
Reverts the files selected in the ListView
```

<a id="sym-1102973"></a>

## SSourceControlSubmitWidget::GetFileItem

Source/Editor/SourceControlWindows/Private/SSourceControlSubmit.h, строка 194 · prototype

```
FFileTreeItem * SSourceControlSubmitWidget::GetFileItem(const FChangelistTreeItemPtr & ChangelistItem)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102934)

<a id="sym-1102974"></a>

## USourceControlSettings::USourceControlSettings

Source/Editor/SourceControlWindows/Private/SourceControlSettings.h, строка 15 · function

```
USourceControlSettings::USourceControlSettings()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1102975"></a>

## __anon1817963f0111::__anon1817963f0202

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 35 · function

```
__anon1817963f0111::__anon1817963f0202()
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Вызывает FSourceControlWindows::ChoosePackagesToCheckIn()
```

<a id="sym-1102976"></a>

## FCheckinResultInfo::FCheckinResultInfo

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 56 · function

```
FCheckinResultInfo::FCheckinResultInfo()
```

AST · строки 56–60

```
57 Инициализирует — : Result(ECommandResult::Failed) , bAutoCheckedOut(false)
59 Пустое тело функции.
```

<a id="sym-1102977"></a>

## SaveDirtyPackages

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 66 · function

```
bool SaveDirtyPackages(bool bUseDialog)
```

AST · строки 66–84

```
68 Объявляет — const bool bPromptUserToSave = bUseDialog;
69 Объявляет — const bool bSaveMapPackages = true;
70 Объявляет — const bool bSaveContentPackages = true;
71 Объявляет — const bool bFastSave = false;
72 Объявляет — const bool bNotifyNoPackagesSaved = false;
73 Объявляет — const bool bCanBeDeclined = true;
75 Объявляет — bool bSaved = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined);
78 Если (bSaved)
80   Записывает в bSaved значение !FEditorFileUtils::HasDirtyPackages()
83 Возвращает bSaved
```

<a id="sym-1102978"></a>

## GetFilesValidationResult

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 86 · function

```
bool GetFilesValidationResult(TArray<FSourceControlStateRef> & InStates,FString & OutValidationTitleText,FString & OutValidationWarningsText,FString & OutValidationErrorsText)
```

AST · строки 86–152

```
88 Объявляет — FSourceControlPreSubmitFilesValidationExDelegate ValidationDelegate = ISourceControlModule::Get().GetRegisteredPreSubmitFilesValidationEx();
90 Объявляет — FSourceControlValidationDelegateResult ValidationResult;
92 Объявляет — bool bValidationResult = true;
94 Если (ValidationDelegate.ExecuteIfBound(InStates, ValidationResult))
96   Объявляет — EMessageSeverity::Type MessageSeverity = EMessageSeverity::Info;
98   Если (ValidationResult.Result == EDataValidationResult::Invalid || ValidationResult.Errors.Num() > 0)
100     Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.FilesValidationError", "File(s) validation failed!").ToString()
101     Записывает в bValidationResult значение false
102     Записывает в MessageSeverity значение EMessageSeverity::Error
104   Иначе
104     Если (ValidationResult.Result == EDataValidationResult::NotValidated || ValidationResult.Warnings.Num() > 0)
106       Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.FilesValidationWarning", "File(s) validation has warnings!").ToString()
107       Записывает в MessageSeverity значение EMessageSeverity::Warning
109     Иначе
111       Записывает в OutValidationTitleText значение LOCTEXT("SourceControl.Submit.FilesValidationSuccess", "File(s) validation successful!").ToString()
114   Объявляет — auto AppendInfo = [](const TArray<FText>& Info, const FText& HeaderFormat, const FText& OverflowFormat, FString& OutText) { const int32 MaxNumLinesDisplayed = 5; int32 NumLinesDisplayed = 0; if (Info.Num() > 0) { if (OutText.Len() > 0) { OutText += LINE_TERMINATOR; } FFormatNamedArguments Args; Args.Add(TEXT("Count"), Info.Num()); OutText += FText::Format(HeaderFormat, Args).ToString(); for (const FText& Line : Info) { if (NumLinesDisplayed >= MaxNumLinesDisplayed) { OutText += LINE_TERMINATOR; OutText += OverflowFormat.ToString(); break; } OutText += LINE_TERMINATOR; OutText += Line.ToString(); ++NumLinesDisplayed; } } };
147   Вызывает AppendInfo(ValidationResult.Errors, LOCTEXT("ValidationErrorsHeader", "Encountered {Count} {Count}|plural(one=error,other=errors):"), LOCTEXT("ValidationErrorsOverflow", "See log for complete list of errors"), OutValidationErrorsText)
148   Вызывает AppendInfo(ValidationResult.Warnings, LOCTEXT("ValidationWarningsHeader", "Encountered {Count} {Count}|plural(one=warning,other=warnings):"), LOCTEXT("ValidationWarningsOverflow", "See log for complete list of warnings"), OutValidationWarningsText)
151 Возвращает bValidationResult
```

<a id="sym-1102979"></a>

## GetFilesValidationResult::__anon1817963f0302

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 115 · function

```
GetFilesValidationResult::__anon1817963f0302(const TArray<FText>& Info, const FText& HeaderFormat, const FText& OverflowFormat, FString& OutText)
```

Лямбда AST · строки 115–145

```
114 Захват лямбды — []
116 Объявляет — const int32 MaxNumLinesDisplayed = 5;
117 Объявляет — int32 NumLinesDisplayed = 0;
119 Если (Info.Num() > 0)
121   Если (OutText.Len() > 0)
123     Обновляет OutText операцией += с LINE_TERMINATOR
126   Объявляет — FFormatNamedArguments Args;
127   Вызывает Args.Add(TEXT("Count"), Info.Num())
128   Обновляет OutText операцией += с FText::Format(HeaderFormat, Args).ToString()
130   Перебор — for (const FText& Line : Info)
132     Если (NumLinesDisplayed >= MaxNumLinesDisplayed)
134       Обновляет OutText операцией += с LINE_TERMINATOR
135       Обновляет OutText операцией += с OverflowFormat.ToString()
136       Выходит из ближайшего цикла или switch — break;
139     Обновляет OutText операцией += с LINE_TERMINATOR
140     Обновляет OutText операцией += с Line.ToString()
142     Операция — ++NumLinesDisplayed
```

<a id="sym-1102980"></a>

## FSourceControlWindows::ChoosePackagesToCheckIn

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 159 · function

```
bool FSourceControlWindows::ChoosePackagesToCheckIn(const FSourceControlWindowsOnCheckInComplete & OnCompleteDelegate)
```

AST · строки 159–231

```
161 Если (!ISourceControlModule::Get().IsEnabled())
163   Объявляет — FCheckinResultInfo ResultInfo;
164   Записывает в ResultInfo.Description значение LOCTEXT("SourceControlDisabled", "Revision control is not enabled.")
165   Вызывает OnCompleteDelegate.ExecuteIfBound(ResultInfo)
167   Возвращает false
170 Если (!ISourceControlModule::Get().GetProvider().IsAvailable())
172   Объявляет — FCheckinResultInfo ResultInfo;
173   Записывает в ResultInfo.Description значение LOCTEXT("NoSCCConnection", "No connection to revision control available!")
175   Объявляет — FMessageLog EditorErrors("EditorErrors");
176   Вызывает EditorErrors.Warning(ResultInfo.Description)->AddToken( FDocumentationToken::Create(TEXT("Engine/UI/SourceControl")))
178   Вызывает EditorErrors.Notify()
180   Вызывает OnCompleteDelegate.ExecuteIfBound(ResultInfo)
182   Возвращает false
185 Если (ISourceControlModule::Get().GetProvider().UsesSnapshots())
187   Вызывает SaveDirtyPackages(/*bUseDialog=*/false)
193 Объявляет — TArray<FString> Filenames = SourceControlHelpers::GetSourceControlLocations();
196 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
197 Объявляет — FSourceControlOperationRef Operation = ISourceControlOperation::Create<FUpdateStatus>();
198 Вызывает SourceControlProvider.Execute( Operation, Filenames, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateStatic(&FSourceControlWindows::ChoosePackagesToCheckInCallback, OnCompleteDelegate))
204 Если (ChoosePackagesToCheckInNotification.IsValid())
206   Вызывает ChoosePackagesToCheckInNotification.Pin()->ExpireAndFadeout()
209 Объявляет — FNotificationInfo Info(LOCTEXT("ChooseAssetsToCheckInIndicator", "Checking for assets to check in..."));
210 Записывает в Info.bFireAndForget значение false
211 Записывает в Info.ExpireDuration значение 0.0f
212 Записывает в Info.FadeOutDuration значение 1.0f
214 Если (SourceControlProvider.CanCancelOperation(Operation))
216   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("ChoosePackagesToCheckIn_CancelButton", "Cancel"), LOCTEXT("ChoosePackagesToCheckIn_CancelButtonTooltip", "Cancel the check in operation."), FSimpleDelegate::CreateStatic(&FSourceControlWindows::ChoosePackagesToCheckInCancelled, Operation) ))
223 Записывает в ChoosePackagesToCheckInNotification значение FSlateNotificationManager::Get().AddNotification(Info)
225 Если (ChoosePackagesToCheckInNotification.IsValid())
227   Вызывает ChoosePackagesToCheckInNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
230 Возвращает true
```

<a id="sym-1102981"></a>

## FSourceControlWindows::CanChoosePackagesToCheckIn

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 234 · function

```
bool FSourceControlWindows::CanChoosePackagesToCheckIn()
```

AST · строки 234–254

```
236 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
238 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable() && !ChoosePackagesToCheckInNotification.IsValid())
242   Объявляет — TOptional<bool> bHasChangesToCheckIn = SourceControlModule.GetProvider().HasChangesToCheckIn();
243   Если (bHasChangesToCheckIn.IsSet())
245     Возвращает bHasChangesToCheckIn.GetValue()
247   Иначе
249     Возвращает true
253 Возвращает false
```

<a id="sym-1102982"></a>

## FSourceControlWindows::SyncLatest

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 256 · function

```
bool FSourceControlWindows::SyncLatest()
```

AST · строки 256–259

```
258 Возвращает SyncRevision(TEXT(""))
```

<a id="sym-1102983"></a>

## FSourceControlWindows::SyncRevision

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 261 · function

```
bool FSourceControlWindows::SyncRevision(const FString & InRevision)
```

AST · строки 261–289

```
263 Объявляет — bool bSaved = SaveDirtyPackages(/*bUseDialog=*/true);
266 Если (!bSaved)
268   Объявляет — FText DialogText = NSLOCTEXT("SourceControlCommands", "UnsavedWarningText", "Warning: There are modified assets which are not being saved. If you sync to latest you may lose your unsaved changes. Do you want to continue?");
269   Объявляет — FText DialogTitle = NSLOCTEXT("SourceControlCommands", "UnsavedWarningTitle", "Unsaved changes");
271   Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, DialogText, DialogTitle);
273   Записывает в bSaved значение (DialogResult == EAppReturnType::Yes)
277 Если (bSaved)
279   Объявляет — bool bSuccess = AssetViewUtils::SyncRevisionFromSourceControl(InRevision);
280   Если (!bSuccess)
282     Объявляет — FText Message(LOCTEXT("SCC_Sync_Failed", "Failed to sync files!"));
283     Вызывает FMessageLog("SourceControl").Notify(Message)
285   Возвращает bSuccess
288 Возвращает false
```

<a id="sym-1102984"></a>

## FSourceControlWindows::CanSyncLatest

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 292 · function

```
bool FSourceControlWindows::CanSyncLatest()
```

AST · строки 292–311

```
294 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
296 Если (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable())
299   Объявляет — TOptional<bool> bHasChangesToSync = SourceControlModule.GetProvider().HasChangesToSync();
300   Если (bHasChangesToSync.IsSet())
302     Возвращает bHasChangesToSync.GetValue()
304   Иначе
306     Возвращает true
310 Возвращает false
```

<a id="sym-1102985"></a>

## FSourceControlWindows::PromptForCheckin

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 314 · function

```
bool FSourceControlWindows::PromptForCheckin(FCheckinResultInfo & OutResultInfo,const TArray<FString> & InPackageNames,const TArray<FString> & InPendingDeletePaths,const TArray<FString> & InConfigFiles,bool bUseSourceControlStateCache)
```

AST · строки 314–661

```
316 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
318 Объявляет — const bool bUsesSnapshots = SourceControlProvider.UsesSnapshots();
319 Объявляет — const bool bUsesChangelists = SourceControlProvider.UsesChangelists();
320 Объявляет — const bool bUsesCheckout = SourceControlProvider.UsesCheckout();
324 Объявляет — TArray<FString> AllFiles = SourceControlHelpers::PackageFilenames(InPackageNames);
325 Вызывает AllFiles.Append(InConfigFiles)
328 Если (!bUseSourceControlStateCache)
330   Объявляет — TArray<FString> UpdateRequest;
331   Вызывает UpdateRequest.Append(AllFiles)
334   Вызывает UpdateRequest.Append(InPendingDeletePaths)
337   Если (UpdateRequest.Num() > 0)
339     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), UpdateRequest)
344 Объявляет — TArray<FSourceControlStateRef> States;
345 Вызывает SourceControlProvider.GetState(AllFiles, States, EStateCacheUsage::Use)
347 Если (InPendingDeletePaths.Num() > 0)
350   Объявляет — TArray<FSourceControlStateRef> PendingDeleteItems = SourceControlProvider.GetCachedStateByPredicate( [&States](const FSourceControlStateRef& State) { return State->IsDeleted() // if the states already contains the pending delete do not bother appending it && !States.Contains(State); } );
360   Вызывает States.Append(PendingDeleteItems)
365 Если (States.Num() == 0)
367   Записывает в OutResultInfo.Result значение ECommandResult::Succeeded
368   Записывает в OutResultInfo.Description значение LOCTEXT("NoAssetsToCheckIn", "No assets to check in!")
370   Объявляет — FMessageLog EditorErrors("EditorErrors");
371   Вызывает EditorErrors.Warning(OutResultInfo.Description)
372   Вызывает EditorErrors.Notify()
375   Возвращает true
380 Объявляет — const bool bValidationEnabled = CVarEnableFilesValidation.GetValueOnGameThread();
381 Объявляет — const bool bValidationRequired = CVarRequireFilesValidation.GetValueOnGameThread() && (bUsesSnapshots || bUsesChangelists);
383 Объявляет — FString ChangelistValidationTitle;
384 Объявляет — FString ChangelistValidationWarningsText;
385 Объявляет — FString ChangelistValidationErrorsText;
386 Объявляет — const bool bValidationResult = bValidationEnabled ? GetFilesValidationResult(States, ChangelistValidationTitle, ChangelistValidationWarningsText, ChangelistValidationErrorsText) : true;
392 Объявляет — FSubmitTitleOverrideParameters SubmitTitleOverrideParameters;
393 Вызывает SubmitTitleOverrideParameters.ToSubmit.SetSubtype<TArray<FString>>(AllFiles)
395 Объявляет — const FText Title = ISourceControlWindowsModule::Get().SubmitTitleOverrideDelegate.IsBound() ? ISourceControlWindowsModule::Get().SubmitTitleOverrideDelegate.Execute(SubmitTitleOverrideParameters) : NSLOCTEXT("SourceControl.ConfirmSubmit", "Title", "Confirm Submit");
401 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(Title) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(800, 700)) .SupportsMaximize(true) .SupportsMinimize(false);
408 Объявляет — const bool bAllowUncheckFiles = !bUsesSnapshots && !bUsesChangelists;
409 Объявляет — const bool bAllowDiffAgainstDepot = SourceControlProvider.AllowsDiffAgainstDepot();
410 Объявляет — const bool bAllowKeepCheckedOut = bUsesCheckout;
412 Объявляет — TSharedRef<SSourceControlSubmitWidget> SourceControlWidget = SNew(SSourceControlSubmitWidget) .ParentWindow(NewWindow) .Items(States) .AllowUncheckFiles(bAllowUncheckFiles) .AllowDiffAgainstDepot(bAllowDiffAgainstDepot) .AllowSubmit(bValidationRequired ? bValidationResult : true) .AllowKeepCheckedOut(bAllowKeepCheckedOut) .ChangeValidationResult(ChangelistValidationTitle) .ChangeValidationWarnings(ChangelistValidationWarningsText) .ChangeValidationErrors(ChangelistValidationErrorsText);
424 Вызывает NewWindow->SetContent( SourceControlWidget )
428 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, NULL)
433 Если (SourceControlWidget->GetResult() == ESubmitResults::SUBMIT_CANCELED)
435   Записывает в OutResultInfo.Result значение ECommandResult::Cancelled
436   Записывает в OutResultInfo.Description значение LOCTEXT("CheckinCancelled", "File check in cancelled.")
438   Возвращает false
443 Объявляет — FChangeListDescription Description;
444 Вызывает SourceControlWidget->FillChangeListDescription(Description)
449 Если (Description.FilesForSubmit.Num() > 0)
451   Вызывает SourceControlHelpers::RevertUnchangedFiles(SourceControlProvider, Description.FilesForSubmit)
453   Если (ISourceControlModule::Get().GetCustomProjects().IsEmpty())
456     Цикл — for (int32 VerifyIndex = Description.FilesForSubmit.Num() - 1; VerifyIndex >= 0; --VerifyIndex)
458       Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Description.FilesForSubmit[VerifyIndex], EStateCacheUsage::Use);
459       Если (SourceControlState.IsValid() && !SourceControlState->IsCheckedOut() && !SourceControlState->IsAdded() && !SourceControlState->IsDeleted())
461         Вызывает Description.FilesForSubmit.RemoveAt(VerifyIndex)
465   Иначе
472 Объявляет — bool bSuccess = true;
474 Объявляет — TArray<FString> CombinedFileList;
475 Вызывает CombinedFileList.Append(Description.FilesForAdd)
476 Вызывает CombinedFileList.Append(Description.FilesForSubmit)
480 Если (CombinedFileList.Num() == 0)
482   Записывает в OutResultInfo.Result значение ECommandResult::Succeeded
484   Если (OutResultInfo.Description.IsEmpty())
486     Записывает в OutResultInfo.Description значение LOCTEXT("SCC_No_Files", "No files were selected to check in to version control.")
489   Возвращает true
494 Если (Description.FilesForAdd.Num() > 0)
496   Записывает в OutResultInfo.FilesAdded значение Description.FilesForAdd
498   Объявляет — const bool bAddSuccess = SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), Description.FilesForAdd) == ECommandResult::Succeeded;
499   Если (!bAddSuccess)
502     Записывает в OutResultInfo.Description значение LOCTEXT("SCC_Add_Files_Error", "One or more files were not able to be marked for add to version control!")
505   Обновляет bSuccess операцией &= с bAddSuccess
510 Если (ISourceControlWindowsModule::Get().SubmitOverrideDelegate.IsBound())
512   Объявляет — SSubmitOverrideParameters SubmitOverrideParameters;
513   Записывает в SubmitOverrideParameters.Description значение Description.Description.ToString()
514   Вызывает SubmitOverrideParameters.ToSubmit.SetSubtype<TArray<FString>>(CombinedFileList)
516   Объявляет — FSubmitOverrideReply SubmitOverrideReply = ISourceControlWindowsModule::Get().SubmitOverrideDelegate.Execute(SubmitOverrideParameters);
517   Выбор ветви — switch (SubmitOverrideReply)
520     Ветка FSubmitOverrideReply::Handled
522       Записывает в OutResultInfo.Result значение ECommandResult::Succeeded
523       Записывает в OutResultInfo.Description значение LOCTEXT("SCC_Checkin_SubmitOverride_Succeeded", "Successfully invoked the submit override!")
524       Возвращает true
528     Ветка FSubmitOverrideReply::Error
530       Записывает в OutResultInfo.Result значение ECommandResult::Failed
531       Записывает в OutResultInfo.Description значение LOCTEXT("SCC_Checkin_SubmitOverride_Failed", "Failed to invoke the submit override!")
532       Возвращает false
536     Ветка FSubmitOverrideReply::ProviderNotSupported
537     Ветка default
539       Выходит из ближайшего цикла или switch — break;
545 Объявляет — FText VirtualizationFailureMsg;
546 Если (!TryToVirtualizeFilesToSubmit(CombinedFileList, Description.Description, VirtualizationFailureMsg))
548   Вызывает FMessageLog("SourceControl").Notify(VirtualizationFailureMsg)
550   Записывает в OutResultInfo.Result значение ECommandResult::Failed
551   Записывает в OutResultInfo.Description значение VirtualizationFailureMsg
553   Возвращает false
556 Объявляет — bool bCheckinSuccess = true;
557 Объявляет — bool bCheckinCancelled = false;
558 Объявляет — bool bSyncLatestNeeded = bUsesSnapshots ? FSourceControlWindows::CanSyncLatest() : false;
560 Объявляет — FText CheckinSuccessMessage;
562 Тело цикла — do
566   Если (bSyncLatestNeeded)
568     Если (!FSourceControlWindows::SyncLatest())
570       Записывает в OutResultInfo.Description значение LOCTEXT("SCC_Checkin_Aborted_Sync", "File check in aborted because the sync to the latest snapshot failed.")
571       Возвращает false
574     Объявляет — TArray<FSourceControlStateRef> Conflicts = ISourceControlModule::Get().GetProvider().GetCachedStateByPredicate( [](const FSourceControlStateRef& State) { return State->IsConflicted(); } );
581     Объявляет — const bool bConflictsRemaining = (Conflicts.Num() > 0);
582     Если (bConflictsRemaining)
584       Записывает в OutResultInfo.Description значение LOCTEXT("SCC_Checkin_Aborted_Conflicts", "File check in aborted because the sync to the latest snapshot resulted in conflicts that need to be resolved.")
585       Возвращает false
591   Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
592   Вызывает CheckInOperation->SetDescription(Description.Description)
593   Вызывает CheckInOperation->SetKeepCheckedOut(SourceControlWidget->WantToKeepCheckedOut())
595   Объявляет — ECommandResult::Type CheckInResult = SourceControlProvider.Execute(CheckInOperation, CombinedFileList);
596   Записывает в bCheckinSuccess значение CheckInResult == ECommandResult::Succeeded
597   Записывает в bCheckinCancelled значение CheckInResult == ECommandResult::Cancelled
602   Записывает в bSyncLatestNeeded значение bUsesSnapshots ? FSourceControlWindows::CanSyncLatest() : false
606   Записывает в CheckinSuccessMessage значение CheckInOperation->GetSuccessMessage()
562 Условие продолжения — ((bUsesSnapshots && bSyncLatestNeeded) && !bCheckinSuccess && !bCheckinCancelled)
610 Обновляет bSuccess операцией &= с bCheckinSuccess
612 Если (bCheckinSuccess)
615   Объявляет — FNotificationInfo Info(CheckinSuccessMessage);
616   Записывает в Info.ExpireDuration значение 8.0f
617   Записывает в Info.HyperlinkText значение LOCTEXT("SCC_Checkin_ShowLog", "Show Message Log")
618   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([](){ FMessageLog("SourceControl").Open(EMessageSeverity::Info, true); })
619   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
622   Вызывает FMessageLog("SourceControl").Info(CheckinSuccessMessage)
624   Записывает в OutResultInfo.Result значение ECommandResult::Succeeded
625   Записывает в OutResultInfo.Description значение CheckinSuccessMessage
626   Записывает в OutResultInfo.FilesSubmitted значение Description.FilesForSubmit
631 Если (bCheckinCancelled)
633   Объявляет — FText Message(LOCTEXT("CheckinCancelled", "File check in cancelled."));
635   Записывает в OutResultInfo.Result значение ECommandResult::Cancelled
636   Записывает в OutResultInfo.Description значение Message
638   Возвращает false
643 Если (!bSuccess)
645   Объявляет — FText Message(LOCTEXT("SCC_Checkin_Failed", "Failed to check in files!"));
646   Вызывает FMessageLog("SourceControl").Notify(Message)
648   Записывает в OutResultInfo.Result значение ECommandResult::Failed
650   Если (!bCheckinSuccess || OutResultInfo.Description.IsEmpty())
652     Записывает в OutResultInfo.Description значение Message
655   Возвращает false
658 Вызывает SourceControlWidget->ClearChangeListDescription()
660 Возвращает true
```

<a id="sym-1102986"></a>

## FSourceControlWindows::PromptForCheckin::__anon1817963f0402

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 352 · function

```
FSourceControlWindows::PromptForCheckin::__anon1817963f0402(const FSourceControlStateRef& State)
```

Лямбда AST · строки 352–356

```
351 Захват лямбды — [&States]
353 Возвращает State->IsDeleted() // if the states already contains the pending delete do not bother appending it && !States.Contains(State)
```

<a id="sym-1102987"></a>

## FSourceControlWindows::PromptForCheckin::__anon1817963f0502

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 576 · function

```
FSourceControlWindows::PromptForCheckin::__anon1817963f0502(const FSourceControlStateRef& State)
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — []
577 Возвращает State->IsConflicted()
```

<a id="sym-1102988"></a>

## FSourceControlWindows::PromptForCheckin::__anon1817963f0602

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 618 · function

```
FSourceControlWindows::PromptForCheckin::__anon1817963f0602()
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Вызывает FMessageLog("SourceControl").Open(EMessageSeverity::Info, true)
```

<a id="sym-1102989"></a>

## FSourceControlWindows::PromptForCheckin

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 664 · function

```
bool FSourceControlWindows::PromptForCheckin(bool bUseSourceControlStateCache,const TArray<FString> & InPackageNames,const TArray<FString> & InPendingDeletePaths,const TArray<FString> & InConfigFiles)
```

AST · строки 664–669

```
666 Объявляет — FCheckinResultInfo ResultInfo;
668 Возвращает PromptForCheckin(ResultInfo, InPackageNames, InPendingDeletePaths, InConfigFiles, bUseSourceControlStateCache)
```

<a id="sym-1102990"></a>

## FSourceControlWindows::PromptForCheckedOut

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 671 · function

```
bool FSourceControlWindows::PromptForCheckedOut(bool bUseSourceControlStateCache,const TArray<FString> & InFileNames,const FCheckedOutSetupInfo & InSetupInfo)
```

AST · строки 671–712

```
673 Объявляет — TArray<FSourceControlStateRef> Items;
675 Если (InFileNames.Num() > 0)
677   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
679   Если (!bUseSourceControlStateCache)
681     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), InFileNames)
684   Вызывает SourceControlProvider.GetState(InFileNames, Items, EStateCacheUsage::Use)
687 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .SizingRule(ESizingRule::Autosized) .ClientSize(FVector2D(800, 600)) .SupportsMaximize(false) .SupportsMinimize(false);
693 Объявляет — TSharedRef<SSourceControlCheckedOutDialog> Widget = SNew(SSourceControlCheckedOutDialog) .ParentWindow(Window) .Items(Items) .ShowColumnAssetName(InSetupInfo.bShowColumnAssetName) .ShowColumnAssetClass(InSetupInfo.bShowColumnAssetClass) .ShowColumnUserName(InSetupInfo.bShowColumnUserName) .MessageText(InSetupInfo.MessageText) .CloseText(InSetupInfo.CloseText) .CheckBoxText(InSetupInfo.CheckboxText);
704 Вызывает Window->SetTitle(InSetupInfo.TitleText)
705 Вызывает Window->SetContent( Widget )
709 Вызывает FSlateApplication::Get().AddModalWindow(Window, NULL)
711 Возвращает Widget->IsCheckBoxChecked()
```

<a id="sym-1102991"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCompleted

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 719 · function

```
void FSourceControlWindows::ChoosePackagesToCheckInCompleted(const TArray<UPackage * > & LoadedPackages,const TArray<FString> & PackageNames,const TArray<FString> & ConfigFiles,FCheckinResultInfo & OutResultInfo)
```

AST · строки 719–751

```
721 Если (ChoosePackagesToCheckInNotification.IsValid())
723   Вызывает ChoosePackagesToCheckInNotification.Pin()->ExpireAndFadeout()
725 Вызывает ChoosePackagesToCheckInNotification.Reset()
728 Объявляет — const FEditorFileUtils::EPromptReturnCode UserResponse = FEditorFileUtils::PromptForCheckoutAndSave(LoadedPackages, true, true);
732 Объявляет — const bool bShouldProceed = (UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Success || UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Declined);
733 Если (!bShouldProceed)
737   Если (UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Failure)
739     Записывает в OutResultInfo.Description значение NSLOCTEXT("UnrealEd", "SCC_Checkin_Aborted", "Check-in aborted as a result of save failure.")
741     Вызывает FMessageDialog::Open(EAppMsgType::Ok, OutResultInfo.Description)
744   Завершает вызов без значения
747 Объявляет — bool bUseSourceControlStateCache = true;
748 Объявляет — TArray<FString> PendingDeletePaths = SourceControlHelpers::GetSourceControlLocations();
750 Вызывает PromptForCheckin(OutResultInfo, PackageNames, PendingDeletePaths, ConfigFiles, bUseSourceControlStateCache)
```

<a id="sym-1102992"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCancelled

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 753 · function

```
void FSourceControlWindows::ChoosePackagesToCheckInCancelled(FSourceControlOperationRef InOperation)
```

AST · строки 753–763

```
755 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
756 Вызывает SourceControlProvider.CancelOperation(InOperation)
758 Если (ChoosePackagesToCheckInNotification.IsValid())
760   Вызывает ChoosePackagesToCheckInNotification.Pin()->ExpireAndFadeout()
762 Вызывает ChoosePackagesToCheckInNotification.Reset()
```

<a id="sym-1102993"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCallback

Source/Editor/SourceControlWindows/Private/SourceControlWindows.cpp, строка 765 · function

```
void FSourceControlWindows::ChoosePackagesToCheckInCallback(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,FSourceControlWindowsOnCheckInComplete OnCompleteDelegate)
```

AST · строки 765–837

```
767 Если (ChoosePackagesToCheckInNotification.IsValid())
769   Вызывает ChoosePackagesToCheckInNotification.Pin()->ExpireAndFadeout()
771 Вызывает ChoosePackagesToCheckInNotification.Reset()
773 Объявляет — FCheckinResultInfo ResultInfo;
775 Если (InResult != ECommandResult::Succeeded)
777   Выбор ветви — switch (InResult)
779     Ветка ECommandResult::Cancelled
780       Записывает в ResultInfo.Result значение ECommandResult::Cancelled
781       Записывает в ResultInfo.Description значение LOCTEXT("CheckInCancelled", "Check in cancelled.")
782       Выходит из ближайшего цикла или switch — break;
784     Ветка ECommandResult::Failed
786       Записывает в ResultInfo.Description значение LOCTEXT("CheckInOperationFailed", "Failed checking revision control status!")
787       Объявляет — FMessageLog EditorErrors("EditorErrors");
788       Вызывает EditorErrors.Warning(ResultInfo.Description)
789       Вызывает EditorErrors.Notify()
793   Вызывает OnCompleteDelegate.ExecuteIfBound(ResultInfo)
795   Завершает вызов без значения
799 Объявляет — TArray<FString> PackageNames;
800 Объявляет — TArray<UPackage*> LoadedPackages;
801 Объявляет — TMap<FString, FSourceControlStatePtr> PackageStates;
802 Вызывает FEditorFileUtils::FindAllSubmittablePackageFiles(PackageStates, true)
804 Объявляет — TArray<FString> ConfigFilesToSubmit;
806 Цикл — for (TMap<FString, FSourceControlStatePtr>::TConstIterator PackageIter(PackageStates); PackageIter; ++PackageIter)
808   Объявляет — const FString PackageName = *PackageIter.Key();
810   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
811   Если (Package != nullptr)
813     Вызывает LoadedPackages.Add(Package)
816   Вызывает PackageNames.Add(PackageName)
820 Объявляет — TMap<FString, FSourceControlStatePtr> ProjectFileStates;
821 Вызывает FEditorFileUtils::FindAllSubmittableProjectFiles(ProjectFileStates)
822 Цикл — for (TMap<FString, FSourceControlStatePtr>::TConstIterator It(ProjectFileStates); It; ++It)
824   Вызывает ConfigFilesToSubmit.Add(It.Key())
828 Объявляет — TMap<FString, FSourceControlStatePtr> ConfigFileStates;
829 Вызывает FEditorFileUtils::FindAllSubmittableConfigFiles(ConfigFileStates)
830 Цикл — for (TMap<FString, FSourceControlStatePtr>::TConstIterator It(ConfigFileStates); It; ++It)
832   Вызывает ConfigFilesToSubmit.Add(It.Key())
835 Вызывает ChoosePackagesToCheckInCompleted(LoadedPackages, PackageNames, ConfigFilesToSubmit, ResultInfo)
836 Вызывает OnCompleteDelegate.ExecuteIfBound(ResultInfo)
```

<a id="sym-1102994"></a>

## FSourceControlWindowsModule::StartupModule

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 32 · prototype

```
void FSourceControlWindowsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103011)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1102995"></a>

## FSourceControlWindowsModule::ShutdownModule

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 37 · prototype

```
void FSourceControlWindowsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103012)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1102996"></a>

## FSourceControlWindowsModule::ShowChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 39 · prototype

```
void FSourceControlWindowsModule::ShowChangelistsTab()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103015)

<a id="sym-1102997"></a>

## FSourceControlWindowsModule::CanShowChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 40 · prototype

```
bool FSourceControlWindowsModule::CanShowChangelistsTab() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103016)

<a id="sym-1102998"></a>

## FSourceControlWindowsModule::ShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 42 · prototype

```
void FSourceControlWindowsModule::ShowSnapshotHistoryTab()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103017)

<a id="sym-1102999"></a>

## FSourceControlWindowsModule::CanShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 43 · prototype

```
bool FSourceControlWindowsModule::CanShowSnapshotHistoryTab() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103018)

<a id="sym-1103000"></a>

## FSourceControlWindowsModule::ShowConflictResolutionTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 45 · prototype

```
void FSourceControlWindowsModule::ShowConflictResolutionTab()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103019)

